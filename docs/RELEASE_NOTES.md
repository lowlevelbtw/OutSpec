# OutSpec v0.1.0-rc1 Release Candidate

OutSpec is a local, read-only Rust CLI that validates one audio/video file against one strict TOML delivery profile using FFprobe.

## Included

- File/container token, duration, and file-size checks.
- Video stream presence, codec, width, height, and exact average-frame-rate checks.
- Audio stream presence, codec, sample-rate, and channel-count checks.
- Terminal, JSON schema v1, and Markdown reports.
- Stable process exit codes (`0` through `4`).
- Windows and Linux x86-64 native build/test matrix with Rust 1.85 MSRV coverage.
- Native synthetic real-FFprobe end-to-end smoke tests on Windows and Linux x86-64.
- macOS release support is deferred; no macOS binary archives are provided.
- SHA-256 archive sidecars and GitHub artifact build-provenance attestations in the release workflow.
- Windows binaries are not Authenticode-signed in v0.1; provenance attestations and checksums do not replace OS-level code signing.

## Important boundaries

This is a metadata-based delivery validator, not a full decoder, perceptual quality evaluator, loudness analyzer, synchronization checker, subtitle certifier, or platform acceptance guarantee. FFprobe must be installed separately and available on `PATH`. v0.1 validates one file against one profile per invocation; it does not provide batch/recursive scanning.

The example profile is fictional and illustrative. It is not an official requirement for any client, broadcaster, platform, or preservation standard.

## Candidate status

This is a release candidate. The tag-triggered workflow creates a draft release for owner review; it does not automatically publish it. Review the platform binaries, checksums, and attestations; test representative customer media on both supported x86-64 operating systems; review the name and attribution; and publish the draft only after all release gates are satisfied.
