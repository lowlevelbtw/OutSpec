# Changelog

All notable changes to OutSpec are documented in this file.

## [Unreleased] — v0.1.0 Release Candidate

**Release state:** Not published. The source candidate is on `main`; no GitHub Release tag or binary assets have been published. The tag-triggered workflow builds platform archives and creates a draft GitHub Release for owner review. A merge or a green CI run is not itself a release.

### Included in the v0.1.0 candidate

- Strict, versioned TOML delivery profiles (`schema_version = 1`) with unknown-key rejection, semantic validation, and exact rational frame-rate rules.
- Read-only FFprobe process adapter using discrete `std::process::Command` arguments, explicit `-i` input selection, concurrent bounded stdout/stderr draining, a 30-second timeout, and defensive JSON normalization.
- Deterministic file, video, and audio validation with all 14 stable finding codes and actionable remediation hints.
- Shared validation report model rendered as terminal text, JSON schema v1, and Markdown.
- Stable process exit codes (`0` through `4`) and output-file safeguards that refuse overwrite and input/profile collisions.
- Windows/Linux build-and-test CI, macOS Intel native build/tests, Apple-silicon target cross-compilation, a real-FFprobe synthetic-media smoke test, and a tag-triggered draft binary-release workflow with SHA-256 sidecars and artifact build-provenance attestations.

### Verification boundaries

The automated FFprobe smoke test generates a synthetic local video/audio file on Ubuntu. It does not replace real-media smoke testing on each target OS. macOS Intel must pass the current native CI matrix before Intel support is claimed; Apple-silicon runtime execution remains a separate verification gate because that target is cross-compiled on Intel. OutSpec remains a metadata-based validator and does not decode every frame or assess perceptual quality, loudness, synchronization, subtitles, or platform certification.
