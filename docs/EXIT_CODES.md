# Exit Codes and CLI Behavior

OutSpec returns stable, format-independent process exit codes so scripts and CI pipelines can distinguish delivery failures from configuration or operational errors.

| Exit Code | Meaning | When Returned |
|---:|---|---|
| `0` | Pass | Media was inspected and all configured delivery requirements passed (also returned for `--help` and `--version`). |
| `1` | Delivery failure | Media was inspected, and one or more configured profile requirements failed. |
| `2` | Usage or profile error | Malformed CLI arguments, unreadable profile file, invalid TOML, unknown profile keys, unsupported `schema_version`, or semantically invalid profile values. |
| `3` | Inspection error | Input file missing/unreadable/not a regular file, `ffprobe` not found on `PATH`, `ffprobe` timeout, non-zero `ffprobe` exit, oversized `ffprobe` stdout, or invalid `ffprobe` JSON. |
| `4` | Report or output error | Report serialization failure, `--output` already exists, `--output` collides with `<INPUT>` or `--profile`, or writing to stdout/file fails. |

## Output Stream Discipline

- `--format terminal|json|markdown` writes the report to `stdout` when `--output` is omitted.
- JSON output contains no progress text, debug logs, or ANSI escape codes.
- Operational errors (exit codes `2`, `3`, and `4`) are written to `stderr`.
- Changing `--format` never changes the exit code.
