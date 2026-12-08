# Changelog

All notable changes to OutSpec are documented in this file.

## [Unreleased] — v0.1.0-rc1 Release Candidate

**Release state:** Not published. The source candidate is on `main`; no GitHub Release tag or binary assets have been published. The tag-triggered workflow builds platform archives and creates a draft GitHub Release for owner review. A merge or a green CI run is not itself a release.

### Included in the v0.1.0-rc1 candidate

- Strict, versioned TOML delivery profiles (`schema_version = 1`) with unknown-key rejection, semantic validation, and exact rational frame-rate rules.
- Read-only FFprobe process adapter using discrete `std::process::Command` arguments, explicit `-i` input selection, concurrent bounded stdout/stderr draining, a 30-second timeout, and defensive JSON normalization.
- Deterministic file, video, and audio validation with all 14 stable finding codes and actionable remediation hints.
- Shared validation report model rendered as terminal text, JSON schema v1, and Markdown.
- Stable process exit codes (`0` through `4`) and output-file safeguards that refuse overwrite and input/profile collisions.
- Windows/Linux/macOS Intel/macOS Apple Silicon native build-and-test CI, Rust 1.85 MSRV coverage, synthetic-media FFprobe smoke tests on all four native targets, package verification, and a tag-triggered draft binary-release workflow with SHA-256 sidecars and artifact build-provenance attestations.

### Verification boundaries

Automated smoke tests generate synthetic local video/audio files and run the real OutSpec CLI with FFprobe on Windows, Linux, macOS Intel, and macOS Apple Silicon. They do not replace testing customer media. The macOS Apple Silicon job builds, packages, and executes the native ARM64 binary on an M1 runner; representative customer media remains a separate release check. OutSpec remains a metadata-based validator and does not decode every frame or assess perceptual quality, loudness, synchronization, subtitles, or platform certification.
