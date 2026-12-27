# Implementation Decisions

This document records the concrete engineering decisions made for OutSpec v0.1.0, including resolutions of the open questions in `09_DECISIONS_AND_OPEN_QUESTIONS.md`.

## 1. FFprobe Process Timeout and Pipe Draining

- **Decision:** Use pure `std` cross-platform bounded execution (`DEFAULT_FFPROBE_TIMEOUT = 30s`) with two dedicated `std::thread` readers draining stdout (capped at `4 MiB`) and stderr (capped at `4 KiB`) concurrently while the main thread polls `Child::try_wait()` every `10 ms`.
- **Rationale:** Zero external timeout dependency; prevents stdout/stderr pipe deadlocks on all platforms; ensures a timed-out child is terminated (`Child::kill()`) and reaped (`Child::wait()`), after which reader threads hit EOF and join cleanly.
- **Trade-off / limitation:** `10 ms` polling adds negligible latency on short `ffprobe` runs. If `ffprobe` ever spawned detached grandchild processes that inherited pipe handles, reader threads could block on join—standard `ffprobe` does not spawn child processes.

## 2. `--output` Overwrite Policy

- **Decision:** Refuse to overwrite an existing `--output` file by default, using atomic `OpenOptions::new().write(true).create_new(true)`. Also explicitly refuse when `--output` matches the `--profile` path or `<INPUT>` media path (comparing raw and canonicalized paths). No `--force` flag in v0.1.
- **Rationale:** Eliminates accidental data loss and TOCTOU overwrite races while keeping CLI surface minimal.

## 3. JSON Report Schema v1

- **Decision:** Frozen as `schema_version = 1` in `src/model.rs` and documented in `docs/REPORT_SCHEMA.md`.
- **Summary counts:** Includes `checks_evaluated`, `checks_passed`, and `checks_failed` (`checks_passed + checks_failed == checks_evaluated`), satisfying both `05_DIAGNOSTICS_AND_EXIT_CODES.md` and the master execution contract.
- **Stream target naming:** Uses FFprobe's stream `index` (`video[<index>]`, `audio[<index>]`), matching `05_DIAGNOSTICS_AND_EXIT_CODES.md` (`video[0]`, `audio[1]`) and uniquely identifying every stream in multi-track files.

## 4. Input Path Representation in Reports

- **Decision:** Preserve the user-supplied input path via `Path::to_string_lossy()` without canonicalizing it into an absolute host path.
- **Rationale:** Keeps reports deterministic across machines and avoids leaking unrelated local directory trees.

## 5. FFprobe Version in Reports

- **Decision:** Do **not** embed the FFprobe version string in `ValidationReport` in v0.1.
- **Rationale:** Keeps JSON and Markdown reports deterministic across environments running different FFprobe patch versions and avoids confusing OutSpec's version with FFprobe's version.

## 6. Format Token Normalization

- **Decision:** Both profile `format_tokens_any` entries and FFprobe `format.format_name` comma-separated tokens are trimmed and ASCII-lowercased. Profile tokens containing commas or blank strings are rejected at profile load time.

## 7. Duration Semantics

- **Decision:** Duration is stored as `f64` seconds. Profile bounds (`min_duration_seconds`, `max_duration_seconds`) must be finite and strictly positive (`> 0.0`), with `min <= max`. Validation boundaries are **inclusive** (`actual < min` fails; `actual > max` fails; `actual == min` and `actual == max` pass). Missing, null, negative, or non-finite FFprobe duration metadata yields `METADATA_UNAVAILABLE` when a duration rule is configured.

## 8. Strict Rational Frame Rates

- **Decision:** Profile `frame_rates_any` requires strict `"<positive_u64>/<positive_u64>"` strings (rejecting decimals like `"29.97"`, bare integers like `"30"`, zero components, signs, and whitespace). Accepted rationals are reduced by GCD so `"60/2"` equals `"30/1"`. FFprobe `avg_frame_rate` values such as `"0/0"` normalize to `None` (unavailable).

## 9. Direct Dependencies

| Crate | Version | Purpose | License | MSRV Status |
|---|---|---|---|---|
| `clap` | `4.5` (`derive`) | CLI argument parsing, `--help`, `--version`, `PathBuf` handling | MIT / Apache-2.0 | Verified by GitHub Actions using Rust 1.85.0 (2026-12-08) |
| `serde` | `1.0` (`derive`) | Strict TOML deserialization (`deny_unknown_fields`) & JSON serialization | MIT / Apache-2.0 | Verified by GitHub Actions using Rust 1.85.0 (2026-12-08) |
| `serde_json` | `1.0` | Defensive `Value`-based FFprobe JSON parsing & JSON report rendering | MIT / Apache-2.0 | Verified by GitHub Actions using Rust 1.85.0 (2026-12-08) |
| `toml` | `0.8` | TOML delivery profile parsing | MIT / Apache-2.0 | Verified by GitHub Actions using Rust 1.85.0 (2026-12-08) |

`thiserror` and `wait-timeout` were intentionally omitted because manual `Display`/`Error` and pure-`std` bounded polling keep the dependency tree minimal.

## 10. Spec Conflict Log

- `05_DIAGNOSTICS_AND_EXIT_CODES.md` illustrative JSON showed `summary.checks_evaluated` and `summary.checks_failed`, while the Master Execution Prompt Section 3.6 also required `checks_passed`. **Resolution:** Included all three fields (`checks_evaluated`, `checks_passed`, `checks_failed`) in `ReportSummary`.
- `03_PROFILE_FORMAT.md` left `[video]`/`[audio]` with `required = false` and zero constraints slightly ambiguous. **Resolution:** Rejected as an ineffective table, consistent with `[file]` requiring at least one constraint and the profile requiring at least one effective rule.


## 11. Explicit FFprobe Input Selection

- **Decision:** Pass `-i` immediately before the user-supplied input path in the FFprobe argument vector.
- **Rationale:** `-i input_url` is an explicitly documented FFprobe input form. Using it makes the input role unambiguous while preserving discrete argument passing and paths containing spaces or Unicode. FFprobe also supports a positional `input_url`; this explicit form is a clarity and testability choice, not a claim that existing dash-prefixed files were proven broken.
- **Local path handling:** Before spawning FFprobe, prefix relative Unix input paths with `./` so protocol-like filenames (e.g., `file:clip.wav`) are opened as local files. Do not canonicalize the path or alter the user-supplied input path in reports.
- **Verification:** The argument order has a regression test, and the CI real-media smoke test exercises FFprobe against a generated file whose name includes spaces and Unicode, plus protocol-like local filenames on Unix. Official FFprobe documentation lists `-i input_url` as an input option: https://ffmpeg.org/ffprobe.html.

## 12. Reproducible CI and Release Packaging

- **Decision:** CI uses `Cargo.lock` with `--locked` for Clippy, tests, and builds. GitHub Actions are pinned to immutable commit SHAs. The native build/test matrix covers Windows x86-64 and Linux x86-64 for v0.1.0-rc1; Ubuntu Rust 1.85 verifies the declared MSRV.
- **Decision:** Each stable native matrix job runs the real-FFprobe smoke suite against the exact binary it just built and tested, then packages and verifies that same binary. Keeping build, smoke-test, and package steps together avoids cross-job artifact handoffs and ensures one platform's cancelled runner does not suppress another platform's smoke test.
- **Decision:** The `v*` tag workflow builds Windows x86-64 and Linux x86-64 binaries on matching native runners; packages each with the repository license and README-linked docs; creates SHA-256 sidecars; and attests the archives using GitHub artifact attestations.
- **Trade-off:** The release workflow creates a draft only. The owner must inspect and publish it. The synthetic-media smoke suite invokes the actual FFprobe executable on locally generated H.264/AAC media and verifies the example profile, all report formats, a deliberate validation failure and exit code, output-overwrite protection, and input-file immutability on both native targets. These synthetic tests do not replace tests against customer media. Owner-approved scope change: macOS release support is deferred because hosted-runner capacity blocked verification. Earlier macOS work is preserved in history; no current macOS release claim is made.
