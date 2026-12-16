<h1 align="center">OutSpec</h1>

<p align="center">
  <strong>Media delivery, checked.</strong>
</p>

<p align="center">
  A local, read-only command-line validator for audio and video delivery requirements.
</p>

<p align="center">
  <a href="https://github.com/lowlevelbtw/OutSpec/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/lowlevelbtw/OutSpec/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Rust-1.85%2B-CE422B?style=flat-square" alt="Rust 1.85 or newer">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-2563eb?style=flat-square" alt="Windows and Linux x86-64">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat-square" alt="Apache 2.0 license">
  <img src="https://img.shields.io/badge/status-v0.1.0--rc1-orange?style=flat-square" alt="Release candidate">
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#what-outspec-checks">Supported checks</a> ·
  <a href="docs/PROFILE_REFERENCE.md">Profile reference</a> ·
  <a href="docs/REPORT_SCHEMA.md">Report schema</a> ·
  <a href="https://github.com/lowlevelbtw/OutSpec/releases">Releases</a>
</p>

---

## What is OutSpec?

Media delivery requirements often live in briefs, spreadsheets, export presets and review messages. OutSpec turns those requirements into reusable, version-controlled TOML profiles that can be checked against actual media files.

It uses FFprobe to inspect local audio and video metadata, compares the results against your profile and explains each detected mismatch with a stable finding code and a suggested remediation.

The goal is simple: make delivery checks repeatable, understandable and suitable for automation without modifying the original media.

## How it works

```mermaid
flowchart TD
    A[Local media file] --> C[FFprobe metadata inspection]
    B[TOML delivery profile] --> D[Profile validation]
    C --> E[Compare metadata with requirements]
    D --> E
    E --> F{Requirements satisfied?}
    F -->|Yes| G[PASS · exit 0]
    F -->|No| H[FAIL · exit 1]
    G --> I[Terminal / JSON / Markdown report]
    H --> I
```

The diagram shows the normal validation path. Usage, inspection and output errors return separate exit codes.

| Stage | What happens |
|---|---|
| **Define** | Express delivery requirements in a reusable TOML profile. |
| **Inspect** | Read media metadata through FFprobe without modifying the input. |
| **Validate** | Evaluate configured file, video and audio rules. |
| **Report** | Return structured findings, expected and actual values, and remediation guidance. |

## What OutSpec checks

| Category | Supported requirements |
|---|---|
| File and container | Format tokens, minimum and maximum duration, maximum file size |
| Video | Stream presence, codec, width, height, exact average frame rate |
| Audio | Stream presence, codec, sample rate, channel count |
| Reporting | Terminal, JSON schema v1 and Markdown |
| Automation | Stable finding codes and format-independent exit codes |

Configured stream constraints apply to every relevant stream, not just the first one. Missing required metadata is reported rather than guessed.

## Quick start

### Prerequisites

- Rust 1.85.0 or newer (Rust 2024 edition) for source builds.
- FFprobe installed and available on `PATH`.

OutSpec does not bundle or install FFprobe. See [Installation](docs/INSTALLATION.md) for platform-specific instructions, archive verification and source builds.

### Build from source

```sh
git clone https://github.com/lowlevelbtw/OutSpec.git
cd OutSpec
cargo build --locked --release
```

### Validate a media file

Linux:

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

Windows PowerShell:

```powershell
.\target\release\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml
```

### Generate a machine-readable report

Linux:

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml --format json --output report.json
```

Windows PowerShell:

```powershell
.\target\release\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml --format json --output report.json
```

Use `--format terminal`, `json` or `markdown` to select the report format. When `--output` is omitted, the report is written to standard output. OutSpec refuses to overwrite an existing output file or write to the input media or profile path.

## Delivery profiles

Profiles are self-contained TOML documents. They let teams keep delivery requirements next to their project files and review changes using normal version control.

```toml
schema_version = 1
name = "Example 1080p Delivery"
description = "A simple MP4/H.264/AAC delivery contract for testing and demonstration."

[file]
format_tokens_any = ["mp4"]
min_duration_seconds = 1.0
max_duration_seconds = 900.0
max_size_bytes = 1_000_000_000

[video]
required = true
codecs_any = ["h264"]
widths_any = [1920]
heights_any = [1080]
frame_rates_any = ["30000/1001", "25/1"]

[audio]
required = true
codecs_any = ["aac"]
sample_rates_hz_any = [48000]
channels_any = [2]
```

This [example profile](profiles/example-1080p.toml) is illustrative, not an official broadcaster, client or platform delivery specification. See the [profile reference](docs/PROFILE_REFERENCE.md) for the complete supported schema.

## Example failure output

```text
OutSpec 0.1.0-rc1 — FAIL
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

This illustrative report shows how OutSpec distinguishes the observed value from the required value and describes the next step.

## Exit codes

| Code | Meaning |
|---:|---|
| `0` | All configured requirements passed |
| `1` | One or more delivery requirements failed |
| `2` | Usage or profile error |
| `3` | Media inspection error |
| `4` | Report or output error |

The exit code does not change with the selected report format. JSON reports are free of progress text and ANSI escape codes. Operational errors go to standard error. See [Exit Codes](docs/EXIT_CODES.md) and [Report Schema](docs/REPORT_SCHEMA.md) for the automation contract.

## The principles behind it

**Keep media read-only.** OutSpec does not repair, transcode or upload the media being inspected.

**Make requirements explicit.** Profiles define the delivery contract instead of relying on implicit presets or assumptions.

**Explain failures.** Findings include stable identifiers, observed and expected values, and suggested remediation.

**Work locally.** The CLI and FFprobe inspect files on the user's machine without requiring a hosted validation service.

**Be honest about scope.** Metadata validation is not a substitute for full decoding, perceptual quality control, audio loudness measurement, subtitle review or platform certification.

## Tests and compatibility

| Platform | v0.1.0-rc1 scope |
|---|---|
| Windows x86-64 | Native CI build, tests, FFprobe smoke and packaging |
| Linux x86-64 | Native CI build, tests, FFprobe smoke and packaging |
| macOS | Deferred; no official binary distribution |

GitHub Actions checks formatting, Clippy, Rust tests, release builds, Rust 1.85 compatibility, synthetic real-FFprobe fixtures and package verification. Synthetic fixtures include video-only, audio-only and multiple-audio-stream cases.

These checks do not replace representative customer-media testing. See [Limitations](docs/LIMITATIONS.md) for the complete scope boundaries.

## Release status

**v0.1.0-rc1 is a release candidate.** Source is available on `main`; binary publication is a separate release step.

The tag-triggered release workflow builds Windows and Linux archives, generates SHA-256 checksums and artifact provenance attestations, and assembles a draft GitHub Release for owner review. The Windows binaries are not Authenticode-signed in v0.1.

See [Release Process](docs/RELEASE_PROCESS.md), [Release Notes](docs/RELEASE_NOTES.md) and the [Releases page](https://github.com/lowlevelbtw/OutSpec/releases). OutSpec remains a working name pending trademark and namespace checks.

## Repository layout

```text
OutSpec/
├── src/                  Rust CLI and validation implementation
├── profiles/             Example delivery profiles
├── tests/                Integration tests and fixtures
├── scripts/              FFprobe smoke and release packaging tools
├── docs/                 Reference and release documentation
├── .github/workflows/    CI and release workflows
├── Cargo.toml
├── Cargo.lock
├── LICENSE
└── README.md
```

## Documentation

| Guide | Purpose |
|---|---|
| [Installation](docs/INSTALLATION.md) | Setup, binary archives and checksum verification |
| [Profile Reference](docs/PROFILE_REFERENCE.md) | Supported TOML rules and matching behavior |
| [Report Schema](docs/REPORT_SCHEMA.md) | JSON contract and finding codes |
| [Exit Codes](docs/EXIT_CODES.md) | CLI behavior and automation |
| [Limitations](docs/LIMITATIONS.md) | Product scope and operational caveats |
| [Implementation Decisions](docs/IMPLEMENTATION_DECISIONS.md) | Architecture and verification choices |
| [Release Process](docs/RELEASE_PROCESS.md) | Build, verification and publication |
| [Release Notes](docs/RELEASE_NOTES.md) | Release candidate details |
| [Project Origin](docs/PROJECT_ORIGIN.md) · [Authors](AUTHORS.md) | Provenance and attribution |

## Contributing

Focused bug reports and pull requests are welcome. Include the operating system, OutSpec and FFprobe versions, reproduction steps, expected behavior and actual results. Use synthetic or shareable media fixtures rather than uploading private customer media.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting changes.

## License

OutSpec is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for the full terms.
