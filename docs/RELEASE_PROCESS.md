# Release Process

OutSpec releases are built from reviewed Git tags. A tag is a public version boundary and must not be created merely because source code has merged.

## Before creating a tag

1. Confirm the version and project name are approved for public use. The release tag must match the Cargo package version exactly after removing the leading `v`; the release workflow enforces this. `OutSpec` remains a working name until the owner completes trademark and namespace checks.
2. Confirm CI is green on the exact `main` commit: formatting, Windows/Linux/macOS Intel/macOS Apple Silicon builds and tests, the Rust 1.85 MSRV job, native real-FFprobe synthetic-media smoke tests on all four native targets, and package verification.
3. Run real customer-media smoke tests on each intended operating system and CPU architecture with FFprobe installed. Record OS, CPU architecture, Rust version, FFprobe version, commands, and observed results. The native M1 CI job proves that the Apple-silicon executable launches and validates generated media on a hosted ARM runner; customer media still needs separate validation.
4. Review `CHANGELOG.md`, `AUTHORS.md`, the Apache-2.0 license, release notes, and generated installation instructions.
5. Resolve all release-blocking findings and verify that README claims match the actual feature set.
6. Create a signed annotated tag from the reviewed `main` commit. The current workflow creates provenance attestations for build archives but does not yet enforce a maintainer tag-signing key; configure a trusted public signing key before claiming verified tag signatures.

7. Decide whether to provide OS-level code signing before a stable release. The v0.1 workflow does not apply Windows Authenticode signing or Apple Developer ID signing/notarization. GitHub artifact provenance attestations and SHA-256 checksums are not substitutes for those signatures. Do not claim signed or notarized binaries unless signing credentials and verification are actually configured and tested.

## Build and draft publication

Push a tag matching `v*` (for example, `v0.1.0-rc1`). The `Release` workflow:

- runs formatting, Clippy, tests, and native synthetic-media FFprobe smoke tests on Windows, Linux, macOS Intel, and macOS Apple Silicon;
- builds Linux x86-64, Windows x86-64, macOS Intel, and macOS Apple Silicon on matching native runners;
- packages each executable with the repository Apache-2.0 license, README, example profile, authorship/contribution information, and every file linked from the README;
- verifies archive contents, executable permissions, and SHA-256 sidecars;
- creates a SHA-256 sidecar for every archive;
- creates a signed GitHub artifact build-provenance attestation for every archive and sidecar;
- creates a combined `SHA256SUMS.txt` manifest;
- creates a **draft** GitHub Release with all archives and checksum files attached.

A draft is not a public release. The owner must inspect the archives, verify SHA-256 values and provenance attestations, test each binary on its target OS with FFprobe installed using representative customer media, review release notes, and explicitly publish the draft.

## Repository protection

Before accepting routine contributions, protect `main`: require the formatting, Windows stable, Ubuntu stable, Ubuntu 1.85, macOS Intel stable, macOS Apple Silicon stable, and all native real-FFprobe smoke checks; disable force pushes and branch deletion. The repository was unprotected when this process was written.

## Rollback

If a draft artifact is wrong, do not publish it. Fix the source or workflow, rerun CI, and create a new candidate tag. Do not silently replace an already-published immutable release asset; publish a corrected version with a new tag and explain the correction in the changelog.
