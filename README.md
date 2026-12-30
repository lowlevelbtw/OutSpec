<h1 align="center">OutSpec</h1>
<p align="center"><strong>Media delivery, checked.</strong></p>
<p align="center">A local media validation CLI built with Rust and FFprobe.</p>

<p align="center">
  <a href="https://github.com/lowlevelbtw/OutSpec/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/lowlevelbtw/OutSpec/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Rust-1.85%2B-CE422B?style=flat-square" alt="Rust 1.85 or newer">
  <img src="https://img.shields.io/badge/Windows%20%2F%20Linux-x86--64-64748b?style=flat-square" alt="Windows and Linux x86-64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat-square" alt="Apache 2.0 license"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/PROFILE_REFERENCE.md">Profiles</a> ·
  <a href="docs/REPORT_SCHEMA.md">Reports</a> ·
  <a href="#documentation">Documentation</a>
</p>

---

## Overview

You finish a video export, then find that it has the wrong resolution, frame rate or audio format. Catching that before delivery is faster than waiting for a rejection and exporting again.

OutSpec checks audio and video files against reusable delivery specifications. Write the requirements in TOML, inspect a local file, and get a report of which requirements passed, which failed and what to fix.

It is built for editors, media teams and developers who repeat the same delivery checks.

- **Repeatable:** version-controlled delivery profiles.
- **Read-only:** media inspection without modifying the source file.
- **Actionable:** stable finding codes, expected and actual values, and suggested fixes.
- **Automation-ready:** terminal, JSON and Markdown reports with predictable exit codes.

## Quick start

The bundled example profile is a illustrative 1080p MP4 delivery check: H.264 video, AAC stereo sound at 48 kHz, and an allowed frame rate of either 25 fps or 30000/1001 fps. You can change those requirements for your own workflow.

Install [FFmpeg/FFprobe](https://ffmpeg.org/download.html) and Rust 1.85 or newer. Ensure `ffprobe` is available on your PATH.

```sh
git clone https://github.com/lowlevelbtw/OutSpec.git
cd OutSpec
cargo build --locked --release
```

**Linux**

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

**Windows PowerShell**

```powershell
.\target\release\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml
```

For installation details, see the [installation guide](docs/INSTALLATION.md).

## How it works

```mermaid
flowchart LR
    A["Media file"] --> B["FFprobe"]
    C["TOML profile"] --> D["Validation"]
    B --> D
    D --> E["Pass / fail report"]
```

| File | Video | Audio |
|---|---|---|
| Container format | Stream presence | Stream presence |
| Duration | Codec | Codec |
| File size | Resolution | Sample rate |
| | Average frame rate | Channel count |

Configured stream rules apply to every relevant stream. Missing metadata produces a finding instead of being silently ignored.

## Delivery profiles

A profile makes the requirements explicit. This example checks for H.264 video at 1920 × 1080 with AAC stereo audio.

```toml
schema_version = 1
name = "1080p Delivery"

[video]
required = true
codecs_any = ["h264"]
widths_any = [1920]
heights_any = [1080]

[audio]
required = true
codecs_any = ["aac"]
sample_rates_hz_any = [48000]
channels_any = [2]
```

Explore the [complete example](profiles/example-1080p.toml) and [profile reference](docs/PROFILE_REFERENCE.md). Example profiles are illustrative, not official platform or broadcaster specifications.

## Reports

A failed requirement produces a diagnostic like this:

```text
FAIL VIDEO_WIDTH_NOT_ALLOWED
  Field:    video[0].width
  Expected: [1920]
  Actual:   1280
  Reason:   Video width is not permitted by this profile.
  Fix:      Export the video stream at an allowed width (1920), then validate again.
```

Choose `--format terminal`, `--format json` or `--format markdown`. Use `--output` to save a report to a new file. Existing files are never overwritten by report generation.

| Exit code | Meaning |
|---:|---|
| 0 | All configured requirements passed |
| 1 | Delivery requirements failed |
| 2 | Usage or profile error |
| 3 | Media inspection error |
| 4 | Report or output error |

See the [report schema](docs/REPORT_SCHEMA.md) and [exit code reference](docs/EXIT_CODES.md) for integration details.

## Compatibility and scope

Windows and Linux x86-64 are the supported release targets. GitHub Actions checks Rust formatting, linting, tests, builds, real-FFprobe synthetic-media validation and release packaging.

OutSpec is a metadata validator, not a full media quality-control system. It does not decode every frame, measure loudness, verify subtitle readability or guarantee platform acceptance. It checks one local file per invocation. macOS distribution is not currently supported.

The source is available now. Binary releases are pending release review; when published, they will appear on [GitHub Releases](https://github.com/lowlevelbtw/OutSpec/releases).

## Documentation

| Guide | Contents |
|---|---|
| [Installation](docs/INSTALLATION.md) | Setup, builds and checksum verification |
| [Profile reference](docs/PROFILE_REFERENCE.md) | Delivery rules and matching semantics |
| [Report schema](docs/REPORT_SCHEMA.md) | Structured output and finding codes |
| [Exit codes](docs/EXIT_CODES.md) | CLI integration |
| [Limitations](docs/LIMITATIONS.md) | Scope and operational caveats |
| [Implementation decisions](docs/IMPLEMENTATION_DECISIONS.md) | Architecture |
| [Release notes](docs/RELEASE_NOTES.md) · [Release process](docs/RELEASE_PROCESS.md) | Release status and verification |

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidance and [AUTHORS.md](AUTHORS.md) for attribution. The [project history](docs/PROJECT_ORIGIN.md) records original design decisions and provenance.

## License

Licensed under [Apache 2.0](LICENSE).
