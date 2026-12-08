# 05 — Diagnostics, Reports, and Exit Codes

## Diagnostic standard

A failed check should answer four questions quickly:

1. **What failed?** Stable finding code and field path.
2. **What was expected?** Profile value or allowed values.
3. **What was observed?** Actual metadata, or an explicit unavailable marker.
4. **What should happen next?** A practical remediation hint.

Avoid generic messages such as `invalid media`, `check failed`, or `wrong format` when more specific evidence exists.

## Finding model

Each finding should contain:

- `code`: stable machine-readable identifier.
- `severity`: `error` for a failing delivery requirement.
- `target`: e.g. `file`, `video[0]`, or `audio[1]`.
- `field`: e.g. `video[0].width`.
- `expected`: structured expected value.
- `actual`: structured actual value or `null` when unavailable.
- `message`: concise human-readable explanation.
- `remediation`: actionable next step.

For v0.1, warnings are not needed unless a real, defined condition warrants one. Do not invent warnings to make the report look richer. A report passes when no error findings exist.

## Stable finding codes

Initial code set:

- `FILE_FORMAT_NOT_ALLOWED`
- `FILE_DURATION_TOO_SHORT`
- `FILE_DURATION_TOO_LONG`
- `FILE_TOO_LARGE`
- `VIDEO_STREAM_MISSING`
- `VIDEO_CODEC_NOT_ALLOWED`
- `VIDEO_WIDTH_NOT_ALLOWED`
- `VIDEO_HEIGHT_NOT_ALLOWED`
- `VIDEO_FRAME_RATE_NOT_ALLOWED`
- `AUDIO_STREAM_MISSING`
- `AUDIO_CODEC_NOT_ALLOWED`
- `AUDIO_SAMPLE_RATE_NOT_ALLOWED`
- `AUDIO_CHANNEL_COUNT_NOT_ALLOWED`
- `METADATA_UNAVAILABLE`

Profile and process errors are not delivery findings; they belong to the application error path and use the corresponding exit code.

A code's meaning must not be repurposed after release. New codes may be added in later versions.

## Multiple stream behavior

If a stream table is configured and several streams of that type exist, validate each stream against the configured constraints. Include each stream's index in the target/field. A failing second audio track must not be hidden by a passing first audio track.

A missing field needed by a configured constraint creates a finding for that stream. An unconfigured field does not create a finding.

## Report result and summary

The shared report structure should include:

```json
{
  "schema_version": 1,
  "outspec_version": "<version>",
  "input": "<path>",
  "profile": {
    "name": "Example 1080p Delivery",
    "schema_version": 1
  },
  "result": "fail",
  "summary": {
    "checks_evaluated": 8,
    "checks_failed": 1
  },
  "findings": [
    {
      "code": "VIDEO_WIDTH_NOT_ALLOWED",
      "severity": "error",
      "target": "video[0]",
      "field": "video[0].width",
      "expected": [1920],
      "actual": 1280,
      "message": "Video width is not permitted by this profile.",
      "remediation": "Export the video stream at 1920 pixels wide, then validate again."
    }
  ]
}
```

This is an illustrative shape. The implementation must define the final JSON schema once, test it, document it, and keep it consistent across versions. Do not claim the illustrative counts above represent a real run.

## Exit codes

| Code | Meaning | When used |
|---:|---|---|
| `0` | Pass | Media was inspected and all configured delivery requirements passed. |
| `1` | Delivery failure | Media was inspected, but one or more profile requirements failed. |
| `2` | Usage/profile error | Invalid CLI arguments, unreadable/invalid profile, unsupported schema version, or semantically invalid profile. |
| `3` | Inspection error | Input unavailable/unreadable, FFprobe missing, FFprobe timeout/failure, or invalid FFprobe output. |
| `4` | Report/output error | Could not write the requested report or encountered a report serialization/output failure. |

The exit code must be independent of report format. JSON and Markdown must not change the validation outcome.

## Report formats

- **Terminal:** concise summary first, then failed checks with expected/actual/remediation details.
- **JSON:** stable machine-readable report schema; no decorative terminal color codes.
- **Markdown:** readable report suitable for pull requests, issue comments, or handoff notes.

When `--output` is omitted, write the selected report to stdout. When writing a file, send operational errors to stderr and return exit code `4` if output cannot be completed.

## Output discipline

- Do not print an unconditional success message before validation finishes.
- Keep progress/noise out of JSON stdout.
- Send operational errors to stderr when no report can be produced.
- Do not include raw unbounded FFprobe stderr in the report.
- Do not leak environment variables or unrelated system information.
