# OutSpec

**Media delivery, checked.**

OutSpec is a local, read-only Rust CLI that validates an audio/video file against a reusable TOML delivery profile using FFprobe and pinpoints every mismatch with actionable remediation hints.

> **Status:** v0.1.0 release candidate. On `main`, GitHub Actions passes formatting, Clippy, tests, and release builds on Windows stable, Ubuntu stable, and Ubuntu Rust 1.85.0; macOS stable is still queued. A real-media smoke test against an installed FFprobe and a formal release tag/binary assets remain outstanding. Treat **OutSpec** as a working name until trademark/namespace checks are completed before a stable release.

## Why OutSpec

Instead of manually checking container, codec, resolution, frame rate, duration, file size, and audio settings across briefs and spreadsheets, keep your delivery rules in Git as a versioned TOML profile and run deterministic checks locally or in CI.

## Prerequisites

- **Rust toolchain** (`rustc >= 1.85.0`, Edition 2024) to build from source.
- **FFprobe** (from FFmpeg) installed and available on `PATH`.

## Quick start

Build from source:

```text
cargo build --release
```

Validate a local media file against a profile:

```text
outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

Choose report format (`terminal`, `json`, or `markdown`) and optional output path:

```text
outspec check final-export.mp4 --profile profiles/example-1080p.toml --format json --output report.json
```

`--output` refuses to overwrite existing files and refuses to write to the input media or profile path.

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

- [Profile Reference](docs/PROFILE_REFERENCE.md) — TOML schema, normalization, and rational frame-rate rules
- [Report Schema](docs/REPORT_SCHEMA.md) — JSON schema v1 contract and stable finding codes
- [Exit Codes](docs/EXIT_CODES.md) — Automation exit codes (`0`–`4`)
- [Limitations](docs/LIMITATIONS.md) — Metadata-only boundaries and what OutSpec does not claim
- [Implementation Decisions](docs/IMPLEMENTATION_DECISIONS.md) — Architectural choices, dependencies, and open verification items
- [Project Origin](docs/PROJECT_ORIGIN.md) & [Authors](AUTHORS.md) — Provenance and attribution
- [Contributing](CONTRIBUTING.md)

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
