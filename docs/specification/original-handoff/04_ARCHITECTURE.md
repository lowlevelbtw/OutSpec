# 04 — Architecture and Data Flow

## Architectural objective

Separate external probing, normalized media facts, validation rules, and report presentation. Keep the program small and testable. Do not introduce abstractions until an actual requirement needs them.

## Proposed project shape

```text
outspec/
├── Cargo.toml
├── README.md
├── LICENSE
├── profiles/
│   └── example-1080p.toml
├── src/
│   ├── main.rs          # Thin process entry point
│   ├── lib.rs           # Public/testable application modules
│   ├── cli.rs           # Argument definitions and orchestration boundary
│   ├── error.rs         # Typed application errors
│   ├── profile.rs       # TOML loading and semantic profile validation
│   ├── model.rs         # Normalized media and report data types
│   ├── probe.rs         # FFprobe process and JSON normalization
│   ├── validate.rs      # Pure profile-vs-metadata checks
│   └── report.rs       # Terminal, JSON, and Markdown renderers
└── tests/
    ├── profile_tests.rs
    ├── validation_tests.rs
    └── cli_tests.rs
```

This is a suggested starting layout, not permission to create unnecessary layers. A smaller layout is acceptable if separation and testability remain clear. Do not create a workspace for v0.1.

## Data flow

1. Parse CLI arguments.
2. Validate input path and load the profile.
3. Execute FFprobe with an argument vector and a bounded execution policy.
4. Parse FFprobe JSON into a normalized internal model.
5. Read file size from local filesystem metadata.
6. Run the validator as deterministic logic over the profile and normalized facts.
7. Build one report model independent of presentation format.
8. Render that report as terminal, JSON, or Markdown.
9. Write to stdout or the selected output file.
10. Return the exit code associated with the result or failure class.

## Boundary responsibilities

### CLI layer

Owns command-line syntax and top-level sequencing. It should not contain media-rule logic.

### Profile layer

Owns TOML deserialization, schema-version checks, unknown-key rejection, and semantic validation. It should produce a validated profile type that the validator can trust.

### Probe layer

Owns FFprobe executable discovery, argument construction, process execution, timeout/error handling, JSON parsing, and conversion into the normalized model. It must not decide whether the media meets a delivery profile.

### Normalized model

Contains only fields required by v0.1. Preserve optionality: unavailable metadata is not the same as zero or an empty string. Preserve stream index and order.

### Validation layer

Pure or as close to pure as practical: given a validated profile and normalized metadata, return checks/findings. No filesystem access, subprocesses, printing, or process exit calls here.

### Report layer

Render one shared report structure in three formats. Rendering must not rerun validation or infer media facts.

## FFprobe invocation

Use the documented FFprobe JSON output and request both container and stream details. The expected argument intent is equivalent to:

```text
ffprobe -v error -show_format -show_streams -of json <INPUT_PATH>
```

Pass arguments separately through the process API. Never build a shell command string. Do not include `-show_frames`, `-show_packets`, or full-payload dumps in v0.1; they are outside the metadata-validation scope and can produce large output.

## Normalized metadata

Minimum normalized information:

### File/container

- format-name token list
- optional duration in seconds, preserving parse failure/unavailability
- actual file size in bytes from filesystem metadata

### Every stream

- FFprobe stream index
- stream type (`video`, `audio`, or other)
- optional codec name
- optional width and height
- optional average frame-rate rational
- optional sample rate
- optional channel count

Other stream types may be preserved as `other` or ignored for v0.1 validation, but must not be mislabeled as audio/video.

## Process and parsing discipline

- No shell invocation.
- Handle path spaces and Unicode.
- Distinguish executable-not-found, process-timeout, non-zero FFprobe exit, invalid JSON, and missing required metadata.
- Keep stderr available for diagnostics but limit how much is retained in a user-facing error.
- Ensure a timed-out child process is terminated and reaped.
- Drain stdout/stderr safely so a full pipe cannot deadlock the child.
- Avoid loading frame/packet payload data.
- Never panic on malformed or missing external metadata.

## Dependencies

Keep the direct dependency set small. Candidate dependencies:

- `clap` for CLI parsing.
- `serde` and `serde_json` for structured data and FFprobe JSON/report output.
- `toml` for profiles.
- `thiserror` for typed errors, if it materially simplifies the error model.
- A small timeout helper only if needed to implement a reliable cross-platform child-process timeout.

Do not add a dependency just because it is common. Before adding one, state the requirement it solves and check its MSRV against the project's declared Rust version. Avoid async runtimes, general-purpose frameworks, plugin loaders, and large media-processing libraries.

## Rust target

- Edition: `2024`.
- Initial declared MSRV target: Rust `1.85.0`.
- Verify `rustc --version` and `cargo --version` in the actual environment before implementation.
- If a required dependency has a higher MSRV, do not silently raise the project's MSRV. Explain the trade-off and ask for owner direction.

## Portability

Build and test on Windows first. Avoid assumptions about executable suffixes, path separators, process behavior, or text encoding. Keep OS-specific logic isolated. Claim Linux/macOS support only after those targets have actually been built and tested.
