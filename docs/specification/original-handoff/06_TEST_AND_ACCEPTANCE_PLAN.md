# 06 — Test Strategy and Acceptance Criteria

## Testing philosophy

Test the rules and contracts, not just whether the binary launches. Every bug discovered during implementation should become a regression test. Prefer deterministic synthetic metadata fixtures for validator tests; do not make the core test suite depend on downloading media or on a developer's personal media library.

## Unit tests

### Profile parsing and validation

- Valid profile with file, video, and audio constraints.
- Valid profile with only file constraints.
- Missing profile name.
- Missing or unsupported schema version.
- Unknown/misspelled key rejected.
- Empty allowed-value list rejected.
- Zero/negative dimensions, sample rate, channels, file size, or durations rejected.
- Invalid and zero-denominator frame-rate rational rejected.
- Minimum duration greater than maximum rejected.
- Profile with no meaningful constraints rejected.

### FFprobe JSON normalization

- Typical file with one video and one audio stream.
- Audio-only input.
- Video-only input.
- Multiple audio streams.
- Multiple video streams.
- Extra subtitle/data stream does not become audio/video.
- Missing optional fields remain absent.
- Null, malformed, or unexpected field types do not panic.
- Format-name tokenization handles comma-separated values and whitespace.
- Rational frame rates preserve exact numerator/denominator semantics.
- `0/0`, invalid denominator, and malformed values are handled as unavailable/invalid.

### Validation engine

- Every rule passes for allowed values.
- Every rule fails for disallowed values with the correct stable code.
- Required video/audio stream absent.
- Optional stream absent.
- Multiple streams: every stream is checked and failures identify the correct index.
- Configured metadata missing creates a finding.
- Unconfigured metadata does not create a finding.
- Minimum/maximum duration boundaries are inclusive.
- Allowed-list matching is exact after the documented normalization.
- Frame-rate comparison uses rational arithmetic, not rounded float equality.
- A report passes only when there are no error findings.

### Report renderers

- Terminal output contains concise result and actionable details.
- JSON parses and matches the documented schema.
- Markdown includes result, profile, summary, and findings.
- The same report model yields the same outcome across all formats.
- JSON stdout contains no progress or diagnostic noise.

## Process/CLI tests

- `--help` and `--version` work.
- Paths with spaces are handled.
- Paths with non-ASCII characters are handled on Windows.
- Missing input path yields exit code `3`.
- Missing profile or invalid profile yields exit code `2`.
- Missing FFprobe yields exit code `3` with installation/PATH guidance.
- FFprobe non-zero exit is surfaced as inspection failure.
- Malformed FFprobe JSON is handled without panic.
- Timeout terminates/reaps child and yields exit code `3`.
- Requested report path that cannot be written yields exit code `4`.
- Passing media/profile yields exit code `0`.
- Delivery mismatch yields exit code `1`.
- Report format does not change the exit code.

## Integration and manual checks

- On Windows, install/use a known FFmpeg distribution and verify OutSpec finds `ffprobe` on PATH.
- Probe at least one locally available video with audio, one audio-only file, and one file containing multiple streams if practical.
- Validate one passing profile and one deliberately failing profile.
- Verify the input file's size and modification timestamp do not change after inspection.
- Verify Unicode and whitespace in file paths.
- Record the exact OS, Rust version, FFprobe version, command, and output for manual checks.

Do not commit copyrighted sample media without clear permission. Do not make network downloads a prerequisite for the unit test suite.

## Build/lint gates

Run and record the actual results of:

```text
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo build --release
```

Also perform a Windows smoke test. Linux/macOS support is claimed only after corresponding builds/tests have run.

## Acceptance criteria

- The documented CLI command works on Windows.
- Profile parsing is strict and versioned.
- FFprobe JSON is normalized without panics on missing/unexpected optional metadata.
- File, video, and audio rules in the v0.1 specification work as documented.
- Rational frame-rate comparisons are exact and tested.
- Every validation failure includes a stable code and actionable feedback.
- Multiple streams are handled consistently and individually.
- Terminal, JSON, and Markdown reflect the same validation report.
- Exit codes `0` through `4` match the documented meanings.
- Media input is never modified.
- No network, database, GUI, conversion, or unapproved scope has been added.
- Format, Clippy, tests, and release build pass, with actual output recorded.
- README, example profile, and stated limitations match implemented behavior.
