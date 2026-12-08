# Report Schema (`schema_version = 1`)

OutSpec builds one shared `ValidationReport` model and renders it as Terminal text, JSON, or Markdown. Rendering never reruns validation or alters the exit code.

## JSON Schema v1 Structure

```json
{
  "schema_version": 1,
  "outspec_version": "0.1.0",
  "input": "final-export.mp4",
  "profile": {
    "name": "Example 1080p Delivery",
    "schema_version": 1
  },
  "result": "fail",
  "summary": {
    "checks_evaluated": 2,
    "checks_passed": 1,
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
      "remediation": "Export the video stream at an allowed width (1920), then validate again."
    }
  ]
}
```

### Field Definitions

- `schema_version` (`u32`): Report contract version. Fixed at `1` for v0.1.
- `outspec_version` (`string`): OutSpec package version (`CARGO_PKG_VERSION`).
- `input` (`string`): User-supplied input media path (lossy UTF-8 representation; not canonicalized to host-specific absolute paths).
- `profile` (`object`): `{ "name": string, "schema_version": u32 }`.
- `result` (`string`): `"pass"` (zero error findings) or `"fail"` (one or more error findings).
- `summary` (`object`): `{ "checks_evaluated": usize, "checks_passed": usize, "checks_failed": usize }`.
- `findings` (`array`): Deterministically ordered list of failure findings (`file` rules, then `video` presence and video streams in stream order, then `audio` presence and audio streams in stream order).

### Finding Object

- `code` (`string`): One of the 14 stable v0.1 finding codes below.
- `severity` (`string`): `"error"` in v0.1.
- `target` (`string`): `"file"`, `"video"`, `"audio"`, `"video[<ffprobe_index>]"`, or `"audio[<ffprobe_index>]"`.
- `field` (`string`): Exact field path (e.g., `"file.duration"`, `"video[0].avg_frame_rate"`, `"audio[1].sample_rate"`).
- `expected` (JSON value): Structured allowed value(s) or bound.
- `actual` (JSON value): Structured observed value, or `null` when metadata is unavailable.
- `message` (`string`): Plain-language explanation.
- `remediation` (`string`): Actionable next step.

## Stable Finding Codes (v0.1)

Existing codes will never be repurposed after release:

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
