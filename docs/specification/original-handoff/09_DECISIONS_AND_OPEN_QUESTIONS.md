# 09 — Decisions and Open Questions

## Decisions made for v0.1

| Area | Decision |
|---|---|
| Product | OutSpec: media delivery validation CLI |
| Main users | Creators/editors and developers/pipeline owners |
| Language | Rust |
| Edition | Rust 2024 |
| Initial MSRV target | Rust 1.85.0; verify against actual dependency requirements |
| First development environment | Windows |
| Portability ambition | Windows/Linux/macOS, but claim only tested targets |
| Metadata tool | External FFprobe executable |
| Profile format | Strict, versioned TOML |
| Inputs | One local media file and one local profile |
| Reports | Terminal, JSON, Markdown |
| Automation | Stable documented exit codes |
| License | Apache-2.0 |
| Network | None in v0.1 |
| File mutation | None; validation is read-only |
| Application shape | One Rust package; no workspace initially |

## Deliberately deferred

- Directory recursion and batch mode.
- Profile inheritance and imports.
- Per-platform preset library.
- Stream-count and stream-selection policies.
- Variable-frame-rate policy and frame-level analysis.
- Bitrate checks (often missing or context-dependent in metadata).
- Pixel format, color primaries/transfer/matrix, bit depth, HDR metadata.
- Audio layout names, loudness, clipping, and sync checks.
- Full decode verification.
- Custom validation rules and scripting.
- GUI, cloud processing, API server, and plugin architecture.

These may become valid later features, but none should be added to v0.1 without evidence of user need and a revised specification.

## Open implementation decisions

Gemini should report evidence and a recommendation rather than silently inventing answers:

1. **Process timeout implementation:** choose a minimal cross-platform method that correctly drains stdout/stderr and kills/reaps a timed-out child. Explain dependencies and platform behavior.
2. **Output overwrite policy:** decide whether `--output` refuses to overwrite an existing file by default or overwrites it. Prefer safe, explicit behavior and document it.
3. **JSON report schema details:** finalize field types/names before implementation and add a schema contract test.
4. **Path representation in reports:** decide whether to retain the original user-supplied path, canonicalize it, or include both. Avoid leaking unrelated absolute paths unnecessarily.
5. **FFprobe version policy:** decide whether to record the FFprobe version in the report; if included, ensure it does not make otherwise deterministic reports unstable.

## Release risks

- OutSpec is a working name, not confirmed legally or namespace-available. Conduct appropriate name/trademark and package/repository collision checks before public launch.
- FFprobe metadata availability varies by container, codec, and file. Missing metadata must be surfaced honestly.
- `format_name` may represent multiple related demuxer identifiers; it is not necessarily a unique extension mapping.
- Metadata inspection is not full decode validation. User-facing copy must preserve that distinction.
- External FFprobe installation is a user prerequisite and must be documented clearly.
- Cross-platform intent is not evidence of cross-platform support. Test before claiming it.

## Change control

If implementation evidence reveals a requirement is ambiguous or infeasible, Gemini must:

1. Identify the exact ambiguity or blocker.
2. Explain the relevant technical evidence.
3. Recommend the smallest change to resolve it.
4. State which documents and tests would need updating.
5. Wait for owner direction before changing product scope.
