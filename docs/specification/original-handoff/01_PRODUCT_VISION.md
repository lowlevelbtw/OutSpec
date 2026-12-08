# 01 — Product Vision

## Product identity

- **Name:** OutSpec (working name; not yet cleared for public use)
- **Category:** Media delivery validation CLI
- **Primary implementation language:** Rust
- **Metadata engine:** External FFprobe executable
- **Profile format:** TOML
- **Initial development environment:** Windows
- **Target direction:** Windows, Linux, and macOS, subject to verified testing
- **License decision:** Apache-2.0
- **Positioning line:** Media delivery, checked.

## One-sentence vision

OutSpec turns media-delivery requirements into reusable, executable contracts and tells developers exactly what failed, why it failed, and what needs to change.

## The problem

A media export can be rejected because one or more technical properties do not match a delivery brief: the container, codec, dimensions, frame rate, audio sample rate, channel count, duration, or file size. Those requirements are often written in different places and checked manually. That creates repetitive work, inconsistent decisions, and feedback that may say only that a file is wrong without identifying the precise mismatch.

## The user and the job

### Creators and editors

They need to check an export against a known delivery specification before sending it to a client, collaborator, or platform.

### Developers and pipeline owners

They need repeatable, scriptable validation that can run locally or in CI, produce machine-readable results, and return a meaningful process exit code.

## Core user promise

Given one local media file and one valid delivery profile, OutSpec will:

1. Inspect the container and media streams.
2. Evaluate every configured requirement.
3. Identify each failed requirement with a stable code and useful context.
4. Explain the expected value and the observed value where available.
5. Provide a practical remediation hint.
6. Return deterministic report data and an exit code suitable for automation.

## Product principles

- **Actionable over cryptic:** report the failed field, expected value, actual value, and a useful next step.
- **Contracts over hard-coded presets:** requirements live in reusable, version-controlled TOML files.
- **Automation-ready by design:** stable exit codes and a documented JSON report contract.
- **Predictable:** the same file metadata and profile should produce the same validation result.
- **Read-only and local:** do not mutate or upload the user's media.
- **Honest about evidence:** metadata checks must not be presented as full decode or perceptual quality assurance.
- **Small but complete:** prefer a focused implementation with tests over architecture for hypothetical future features.

## What success looks like

A developer can place a profile in a repository, run OutSpec against an exported file, and receive a clear failure such as:

```text
FAIL VIDEO_WIDTH_NOT_ALLOWED
  Field:    video[0].width
  Expected: one of [1920]
  Actual:   1280
  Fix:      Export the video stream at 1920 pixels wide, then validate again.
```

The same result must be available in JSON for scripts and CI systems.

## What OutSpec is not

OutSpec v0.1 is not:

- A video editor, transcoder, encoder, or export-preset manager.
- A cloud media platform or upload service.
- A full decode-integrity scanner.
- A visual-quality or perceptual-quality evaluator.
- An audio loudness, clipping, or mixing analyzer.
- A proof of audio/video synchronization.
- A subtitle readability or accessibility certifier.
- A platform-specific certification or guarantee of acceptance.

These exclusions are intentional. Claiming more than the underlying checks prove would undermine trust.

## Why build it

The project should earn adoption through usefulness: fast checks, profiles that teams can share, stable machine output, precise failure messages, a low-friction CLI, and reliable behavior across operating systems. Popularity is an outcome to earn, not a requirement that justifies adding features before users need them.
