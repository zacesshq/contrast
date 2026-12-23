# Security Policy

Zacess Contrast reads scheme files that people download from anywhere and runs in CI on pull
requests from strangers. A file that makes the checker do more than read colours and print a report
is taken seriously.

## Scope

In scope:

- A scheme or configuration file that makes the checker read or write any file other than the ones
  named on the command line
- A file that makes the checker run a command, follow an include or reach the network
- A crash, hang or unbounded memory use from a malformed file within the documented size limits
- Report output that lets a scheme name inject Markdown, HTML or terminal escape codes where the
  report is shown, such as a job summary or a terminal
- The npm package reading a file it was not given

## Out of scope

- How a terminal itself reads its config (report those to its makers)
- Vulnerabilities in Rust crates or npm packages with no demonstrated impact on this tool (report
  those upstream)
- A contrast result you disagree with (use the
  [wrong result form](https://github.com/zacesshq/contrast/issues/new?template=wrong_result.yml))

## Supported versions

Only the latest release and the latest commit on `main` receive security fixes.

## Reporting a vulnerability

> [!IMPORTANT]
> Report privately, never in a public issue or discussion. Use
> [GitHub private vulnerability reporting](https://github.com/zacesshq/contrast/security/advisories/new)
> or email [security@zacess.com](mailto:security@zacess.com) with details and reproduction steps.
> Expect an acknowledgement within a few days.

The organisation's [security policy](https://github.com/zacesshq/.github/blob/main/SECURITY.md)
covers every Zacess repository. This file takes precedence where the two differ.
