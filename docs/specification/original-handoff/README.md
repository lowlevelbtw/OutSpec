# OutSpec

**Media delivery, checked.**

A Rust-powered, FFprobe-backed media validation CLI. OutSpec inspects audio/video streams, enforces TOML-defined delivery constraints, and pinpoints failures through actionable diagnostics and machine-readable reports. Built for repeatable, CI-friendly validation.

## What it does

Give OutSpec a local media file and a delivery profile. It inspects the file's container and streams, checks the available metadata against the profile, and reports exactly which requirements passed or failed and what needs attention.

```text
outspec check final-export.mp4 --profile profiles/1080p-delivery.toml
```

The same validation result can be emitted as terminal text, JSON, or Markdown, making OutSpec useful both to people reviewing exports and to scripts or CI pipelines.

## Why it exists

Media delivery requirements are often scattered across briefs, spreadsheets, export presets, and review messages. Manual checks are inconsistent, and a failed delivery can come back with vague feedback. OutSpec turns those requirements into reusable, version-controlled contracts and returns actionable diagnostics when a file does not meet them.

## v0.1 boundaries

- Local audio/video file inspection.
- External `ffprobe` process for metadata extraction.
- Versioned TOML delivery profiles.
- Container, duration, file-size, video-stream, and audio-stream checks.
- Terminal, JSON, and Markdown reports.
- Stable exit codes for scripting and CI.
- Read-only operation: OutSpec does not edit, convert, upload, or delete media.

OutSpec v0.1 is a **metadata-based delivery validator**, not a full media decoder or perceptual quality-control system. It does not certify visual quality, detect every corrupt frame, assess audio clipping, prove audio/video synchronization, judge subtitle readability, or guarantee acceptance by a third-party platform.

## Development status

This repository begins from a product and engineering specification. Treat the name **OutSpec** as a working name until a proper name/trademark collision review is completed before public release.

## License

Planned license: Apache License 2.0 (`Apache-2.0`). Add the standard license text when the repository is initialized.

## Project documents

Start with [`GEMINI_START_HERE.md`](GEMINI_START_HERE.md). It tells the implementation agent how to inspect the repository, follow the specification, and begin without creating unnecessary architecture or code.

The full product and engineering handoff is in the numbered documents in this folder.
