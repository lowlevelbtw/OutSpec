# 02 — v0.1 Product Requirements

## Release objective

Deliver a dependable first version that validates one local media file against one TOML profile and reports actionable, deterministic results.

## Primary workflow

```text
Local media file + TOML delivery profile
                 |
                 v
          OutSpec CLI
                 |
        FFprobe metadata inspection
                 |
         Normalized media model
                 |
          Profile validation
                 |
     Terminal / JSON / Markdown report
                 |
          Stable exit code
```

## Required v0.1 capabilities

### Input and CLI

- Accept one local media file path.
- Accept one TOML profile path.
- Provide `--help` and `--version`.
- Support a report format selector: `terminal`, `json`, or `markdown`.
- Support an optional output file path; when omitted, write the report to stdout.
- Handle paths containing spaces and non-ASCII characters, especially on Windows.
- Reject unsupported options and malformed arguments with a clear message.

Proposed command:

```text
outspec check <INPUT> --profile <PROFILE> [--format terminal|json|markdown] [--output <PATH>]
```

Default format: `terminal`.

### Metadata inspection

- Locate `ffprobe` on PATH by default.
- Invoke FFprobe as a child process using discrete arguments, never by concatenating a shell command.
- Request container and stream metadata in JSON.
- Parse the format/container section and each stream section.
- Preserve stream order and stream indexes.
- Normalize only fields used by v0.1 validation.
- Handle missing, null, malformed, and non-applicable fields without panicking.
- Surface FFprobe stderr in a controlled, useful diagnostic when inspection fails.
- Apply a bounded process timeout and avoid unbounded diagnostic capture. If a safe cross-platform implementation proves too costly, report the trade-off before weakening this requirement.

### v0.1 validation fields

| Scope | Supported requirement | Source |
|---|---|---|
| File | Allowed format tokens | FFprobe format `format_name` tokens |
| File | Minimum duration | FFprobe format `duration` |
| File | Maximum duration | FFprobe format `duration` |
| File | Maximum file size | Filesystem metadata |
| Video | Required/optional video stream | Stream inventory |
| Video | Allowed codec names | Stream `codec_name` |
| Video | Allowed widths | Stream `width` |
| Video | Allowed heights | Stream `height` |
| Video | Allowed average frame rates | Stream `avg_frame_rate`, parsed rationally |
| Audio | Required/optional audio stream | Stream inventory |
| Audio | Allowed codec names | Stream `codec_name` |
| Audio | Allowed sample rates | Stream `sample_rate` |
| Audio | Allowed channel counts | Stream `channels` |

For a configured stream table, all streams of that media type are checked against the configured stream constraints. The profile can require that at least one stream of that type exists. Extra streams are not rejected merely because there is more than one; v0.1 does not implement stream-count rules.

### Reports

Every report must include:

- OutSpec version.
- Input path as supplied or a clearly documented normalized representation.
- Profile name and schema version.
- Overall result: `pass` or `fail`.
- Summary counts for checks evaluated and checks failed.
- A stable list of findings.
- For every failed rule: stable code, severity, field/target, expected value, actual value when available, plain-language explanation, and remediation hint.

The JSON output is a public interface. Keep its field names stable after v0.1 and document any future breaking changes.

### Safety and data handling

- Operate only on local file paths in v0.1.
- Do not make network requests.
- Do not modify, rename, move, delete, or re-encode the input file.
- Do not invoke a shell to run FFprobe.
- Do not execute profile contents; TOML is data only.
- Do not silently accept an unsupported profile schema version.

## Explicit non-goals for v0.1

- Batch and recursive directory scanning.
- Network URLs, cloud storage, or uploads.
- Media conversion, repair, transcoding, or automatic fixes.
- GUI, web dashboard, daemon, database, or plugin system.
- Frame-by-frame, packet-by-packet, or full decode verification.
- Visual similarity, color, sharpness, or perceptual evaluation.
- Audio loudness, clipping, phase, or sync analysis.
- Subtitle OCR, language, or readability checks.
- Platform API integrations or platform certification.
- Custom scripting inside profiles.

## Definition of done

v0.1 is done only when all required acceptance criteria in `06_TEST_AND_ACCEPTANCE_PLAN.md` pass, the Windows path has been exercised, the README does not overclaim, and known limitations are documented. A calendar target never overrides a failed quality gate.
