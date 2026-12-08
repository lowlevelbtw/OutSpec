# OutSpec

**Media delivery, checked.**

OutSpec is a local, read-only Rust CLI that validates one audio/video file against a reusable TOML delivery profile using FFprobe. It reports every detected mismatch with a stable finding code and a suggested remediation.

> **Status:** v0.1.0 release candidate. Source is available on `main`. CI covers native Windows, Linux, macOS Intel, and Apple Silicon builds/tests, plus synthetic real-FFprobe end-to-end smoke tests on all four native targets. The Apple-silicon executable is built and run on a native M1 GitHub-hosted runner. Synthetic test media does not replace testing your own delivery files. Synthetic test media does not replace testing your own delivery files. Binary archives are built by the tag-triggered release workflow and assembled as a draft GitHub Release for owner review; they are not automatically published. **OutSpec** remains a working name pending trademark and namespace checks.

## Why OutSpec

Media delivery requirements often live in briefs, spreadsheets, export presets, and review messages. OutSpec makes those requirements version-controlled TOML files that can be run locally or in CI. This is intended for teams that need repeatable metadata checks and machine-readable pass/fail results—not a replacement for full media quality control.

## Prerequisites

- Rust 1.85.0 or newer to build from source (Rust 2024 edition).
- **FFprobe** installed and available on `PATH`. OutSpec does not bundle, install, or update FFprobe.

See [Installation](docs/INSTALLATION.md) for binary archives, checksum verification, and source builds. When a release is published, platform archives appear on the [GitHub Releases page](https://github.com/lowlevelbtw/OutSpec/releases).

## Quick start

Build from source:

```sh
cargo build --locked --release
```

Validate a local media file against the example profile (Linux/macOS):

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

On Windows PowerShell:

```powershell
.\target\release\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml
```

Choose report format (`terminal`, `json`, or `markdown`) and an optional output path:

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml --format json --output report.json
```

`--output` refuses to overwrite an existing file and refuses to write to the input media or profile path.

## Example failure output

```text
OutSpec 0.1.0 — FAIL
Input:   final-export.mp4
Profile: Example 1080p Delivery (schema v1)
Checks:  13 evaluated, 12 passed, 1 failed

FAIL VIDEO_WIDTH_NOT_ALLOWED
  Field:    video[0].width
  Expected: [1920]
  Actual:   1280
  Reason:   Video width is not permitted by this profile.
  Fix:      Export the video stream at an allowed width (1920), then validate again.
```

## Documentation

- [Installation](docs/INSTALLATION.md) — binaries, checksums, FFprobe prerequisite, and source builds
- [Profile Reference](docs/PROFILE_REFERENCE.md) — TOML schema and matching rules
- [Report Schema](docs/REPORT_SCHEMA.md) — JSON schema v1 and stable finding codes
- [Exit Codes](docs/EXIT_CODES.md) — automation exit codes (`0`–`4`)
- [Limitations](docs/LIMITATIONS.md) — what metadata validation does and does not prove
- [Implementation Decisions](docs/IMPLEMENTATION_DECISIONS.md) — architectural choices and verification notes
- [Project Origin](docs/PROJECT_ORIGIN.md) and [Authors](AUTHORS.md) — provenance and attribution
- [Release Process](docs/RELEASE_PROCESS.md) and [Release Notes](docs/RELEASE_NOTES.md)
- [Contributing](CONTRIBUTING.md)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
