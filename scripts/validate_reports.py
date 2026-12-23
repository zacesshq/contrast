"""Validate the JSON and SARIF reports against their schemas.

Runs the release binary over every fixture in each report format, then checks the JSON output
against schema/report.schema.json and the SARIF output against the official OASIS SARIF 2.1.0
schema. The SARIF schema is downloaded once from a pinned commit and its digest is checked.

Usage: python scripts/validate_reports.py [path/to/zacess-contrast]
Needs: jsonschema 4.18 or newer
"""

import hashlib
import json
import subprocess
import sys
from pathlib import Path
from urllib.request import urlopen

from jsonschema import Draft4Validator, Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[1]
SARIF_SCHEMA = ROOT / "target" / "sarif-schema-2.1.0.json"
SARIF_URL = (
    "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/"
    "d428b42f8d4770c02cad2978d55b17252462eb2b/sarif-2.1/schema/sarif-schema-2.1.0.json"
)
SARIF_SHA256 = "c3b4bb2d6093897483348925aaa73af03b3e3f4bd4ca38cef26dcb4212a2682e"


def sarif_validator():
    if not SARIF_SCHEMA.exists():
        SARIF_SCHEMA.parent.mkdir(exist_ok=True)
        SARIF_SCHEMA.write_bytes(urlopen(SARIF_URL, timeout=30).read())
    raw = SARIF_SCHEMA.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != SARIF_SHA256:
        sys.exit(f"the SARIF schema digest is {digest}, expected {SARIF_SHA256}")
    return Draft4Validator(json.loads(raw))


def report_validator():
    schemas = {}
    for name in ("report.schema.json", "config.schema.json"):
        schema = json.loads((ROOT / "schema" / name).read_text())
        Draft202012Validator.check_schema(schema)
        schemas[name] = schema
    registry = Registry().with_resources(
        (schema["$id"], Resource.from_contents(schema)) for schema in schemas.values()
    )
    return (
        Draft202012Validator(schemas["report.schema.json"], registry=registry),
        Draft202012Validator(schemas["config.schema.json"]),
    )


def run(binary, args, allowed=(0, 1)):
    proc = subprocess.run([binary, *args], capture_output=True, text=True, check=False)
    if proc.returncode not in allowed:
        sys.exit(f"{' '.join(args)} exited {proc.returncode}: {proc.stderr}")
    return proc.returncode, json.loads(proc.stdout)


def check(validator, document, label):
    errors = sorted(validator.iter_errors(document), key=lambda e: list(e.path))
    for error in errors[:10]:
        print(f"{label}: {'/'.join(map(str, error.path))}: {error.message}")
    if errors:
        sys.exit(f"{label}: {len(errors)} schema errors")


def main():
    binary = sys.argv[1] if len(sys.argv) > 1 else str(ROOT / "target/release/zacess-contrast")
    sarif = sarif_validator()
    report, config = report_validator()
    for example in sorted((ROOT / "tests/fixtures/config").glob("*.json")):
        check(config, json.loads(example.read_text()), example.name)
    fixtures = sorted(
        str(p.relative_to(ROOT))
        for p in (ROOT / "tests/fixtures").rglob("*")
        if p.is_file() and p.parent.name not in ("config", "invalid") and p.name != "LICENSE"
    )
    runs = 0
    variants = [[], ["--level", "aaa"], ["--strict-ansi"], ["--wallpaper", "#000000"]]
    for extra in variants:
        for fixture in fixtures:
            code, doc = run(binary, [*extra, "--json", fixture])
            check(report, doc, f"JSON {fixture}")
            if (doc["result"] == "fail") != (code == 1):
                sys.exit(f"{fixture}: result {doc['result']} but exit {code}")
            code, log = run(binary, [*extra, "--sarif", fixture])
            check(sarif, log, f"SARIF {fixture}")
            errors = [r for r in log["runs"][0]["results"] if r["level"] == "error"]
            if bool(errors) != (code == 1):
                sys.exit(f"{fixture}: {len(errors)} SARIF errors but exit {code}")
            runs += 2
    # every file in one run, as the Action calls it
    _, doc = run(binary, ["--json", *fixtures])
    check(report, doc, "JSON for every fixture")
    _, log = run(binary, ["--sarif", *fixtures])
    check(sarif, log, "SARIF for every fixture")
    results = log["runs"][0]["results"]
    located = sum(1 for r in results if "region" in r["locations"][0]["physicalLocation"])
    print(
        f"validated {runs + 2} reports over {len(fixtures)} fixtures: "
        f"{doc['summary']['schemes']} schemes, {len(results)} SARIF results, {located} with a line"
    )


if __name__ == "__main__":
    main()
