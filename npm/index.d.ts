/** What a run printed and how it ended. */
export interface Outcome {
  /** 0 when every required pair passes, 1 when a pair fails and 2 when something could not be read. */
  code: number;
  stdout: string;
  stderr: string;
}

/**
 * Runs zacess-contrast with the same arguments as the command line, such as
 * `["--json", "theme.toml"]`. Relative file names resolve against `cwd`.
 */
export function run(args: string[], options?: { cwd?: string }): Outcome;
