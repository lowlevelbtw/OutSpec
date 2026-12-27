# Profile Reference (`schema_version = 1`)

OutSpec delivery profiles are strict, versioned TOML files. Unknown keys at any level and unsupported schema versions fail profile loading with exit code `2`.

## Complete Example

See [`profiles/example-1080p.toml`](../profiles/example-1080p.toml):

```toml
schema_version = 1
name = "Example 1080p Delivery"
description = "A simple MP4/H.264/AAC delivery contract for testing and demonstration."

[file]
format_tokens_any = ["mp4"]
min_duration_seconds = 1.0
max_duration_seconds = 900.0
max_size_bytes = 1_000_000_000

[video]
required = true
codecs_any = ["h264"]
widths_any = [1920]
heights_any = [1080]
frame_rates_any = ["30000/1001", "25/1"]

[audio]
required = true
codecs_any = ["aac"]
sample_rates_hz_any = [48000]
channels_any = [2]
```

## Root Keys

| Key | Type | Required | Rules |
|---|---|---|---|
| `schema_version` | integer | Yes | Must equal `1` in OutSpec v0.1. |
| `name` | string | Yes | Must be non-empty after trimming whitespace. |
| `description` | string | No | Optional human-readable description. |

A profile must contain at least one effective rule across `[file]`, `[video]`, or `[audio]`.

## `[file]` Table (Optional)

If present, must contain at least one constraint.

| Key | Type | Validation Rules |
|---|---|---|
| `format_tokens_any` | array of strings | Non-empty; entries trimmed and ASCII-lowercased; blank entries and embedded commas (`,`) rejected. Passes if any configured token matches a comma-separated token from FFprobe's `format.format_name`. |
| `min_duration_seconds` | float | Finite and `> 0.0`. Inclusive lower bound (`actual >= min`). |
| `max_duration_seconds` | float | Finite and `> 0.0`. Inclusive upper bound (`actual <= max`). Must satisfy `min <= max` when both are set. |
| `max_size_bytes` | integer | Positive (`> 0`). Inclusive upper bound compared against local filesystem metadata. |

**Container note:** FFprobe's `format_name` lists demuxer identifiers (e.g., `mov,mp4,m4a,3gp,3g2,mj2`), not necessarily a unique file extension or branded container variant.

## `[video]` Table (Optional)

If present, `required` is mandatory. If `required = false`, at least one stream constraint must also be configured.

| Key | Type | Validation Rules |
|---|---|---|
| `required` | boolean | `true` requires at least one video stream; `false` allows zero video streams, but any video streams present are still checked. |
| `codecs_any` | array of strings | Non-empty; trimmed and ASCII-lowercased; compared against stream `codec_name`. |
| `widths_any` | array of integers | Non-empty; positive `u32` pixel widths. |
| `heights_any` | array of integers | Non-empty; positive `u32` pixel heights. |
| `frame_rates_any` | array of strings | Non-empty; strict `"N/D"` positive integer rationals (e.g., `"30000/1001"`, `"25/1"`). Reduced by GCD and compared with exact rational arithmetic against FFprobe `avg_frame_rate`. Decimals (e.g., `"29.97"`) and zero components are rejected. |

## `[audio]` Table (Optional)

If present, `required` is mandatory. If `required = false`, at least one stream constraint must also be configured.

| Key | Type | Validation Rules |
|---|---|---|
| `required` | boolean | `true` requires at least one audio stream; `false` allows zero audio streams, but any audio streams present are still checked. |
| `codecs_any` | array of strings | Non-empty; trimmed and ASCII-lowercased; compared against stream `codec_name`. |
| `sample_rates_hz_any` | array of integers | Non-empty; positive `u32` Hz values (e.g., `48000`). |
| `channels_any` | array of integers | Non-empty; positive `u32` channel counts (e.g., `2`). |

## Matching Semantics

- Every stream of a configured media type (`video` or `audio`) is evaluated individually; a passing first track never hides a failing second track.
- Subtitle, data, and attachment streams are preserved as `other` and never mislabeled as video or audio. Embedded cover art reported by FFprobe as a video stream with `disposition.attached_pic = 1` is also treated as non-video (`other`); it neither satisfies a required video rule nor participates in video constraints.
- Missing or unparseable metadata for a configured rule produces a `METADATA_UNAVAILABLE` failure finding. Unconfigured rules are never evaluated.
