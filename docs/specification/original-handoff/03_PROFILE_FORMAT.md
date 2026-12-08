# 03 — TOML Delivery Profile Contract

## Contract goals

Profiles must be readable by humans, easy to store in Git, explicit about allowed values, and strict enough that typos do not silently disable checks.

## Versioning

Every profile must contain `schema_version = 1`. Unknown schema versions fail profile loading. Unknown keys fail profile loading. Do not silently ignore misspelled keys.

## Example profile

See [`profiles/example-1080p.toml`](profiles/example-1080p.toml).

```toml
schema_version = 1
name = "Example 1080p Delivery"
description = "A simple MP4/H.264/AAC delivery contract."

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

## Root keys

- `schema_version` — required integer; v0.1 accepts only `1`.
- `name` — required non-empty string.
- `description` — optional string.

## `[file]`

All keys are optional, but the table must contain at least one supported constraint if present.

- `format_tokens_any`: non-empty array of FFprobe format-name tokens. A match occurs if any configured token is present in the tokenized FFprobe `format_name` value.
- `min_duration_seconds`: optional finite positive number.
- `max_duration_seconds`: optional finite positive number.
- `max_size_bytes`: optional positive integer, compared with the actual local file size.

If both duration bounds exist, minimum must not exceed maximum.

**Container naming caveat:** FFprobe's `format_name` can contain multiple comma-separated demuxer names. These are FFmpeg format identifiers, not guaranteed one-to-one file extensions. OutSpec must document this matching behavior and must not claim that the token uniquely identifies a branded container variant.

## `[video]`

If this table exists, `required` is mandatory. At least one of `required` or a stream constraint must be present (the table itself is meaningful when it requires a stream).

- `required`: boolean. `true` requires at least one video stream. `false` allows the file to have no video stream; if video streams do exist, configured constraints are applied to them.
- `codecs_any`: non-empty list of accepted codec names, compared case-insensitively after normalization.
- `widths_any`: non-empty list of positive pixel widths.
- `heights_any`: non-empty list of positive pixel heights.
- `frame_rates_any`: non-empty list of positive rational rates as strings, for example `"30000/1001"` or `"25/1"`.

Use FFprobe `avg_frame_rate` for the v0.1 frame-rate comparison. Parse and compare as a rational value; do not compare rounded floating-point display values. Invalid or unavailable actual frame-rate metadata when a frame-rate constraint is configured is a validation failure with an explicit metadata-unavailable code. Do not infer constant or variable frame rate from a simplistic comparison of `r_frame_rate` and `avg_frame_rate`.

## `[audio]`

If this table exists, `required` is mandatory.

- `required`: boolean. `true` requires at least one audio stream. `false` allows no audio stream; if audio streams exist, configured constraints are applied to them.
- `codecs_any`: non-empty list of accepted codec names, compared case-insensitively after normalization.
- `sample_rates_hz_any`: non-empty list of positive sample rates in Hz.
- `channels_any`: non-empty list of positive channel counts.

## Matching semantics

- `*_any` means that the actual value must equal at least one entry in the configured list.
- If a stream table is configured and one or more streams of that type exist, every stream of that type is checked against every configured constraint in that table.
- `required = true` checks presence, not exact stream count.
- `required = false` makes presence optional; it does not disable checks for streams that are present.
- If a constraint is configured but the actual metadata needed to evaluate it is absent or invalid, create a failure finding. Do not silently skip it.
- If a constraint is not configured, do not evaluate or invent a default expectation for it.
- Profiles must contain at least one meaningful rule across `[file]`, `[video]`, or `[audio]`.

## Validation of profile data

Reject:

- Missing or unsupported `schema_version`.
- Empty/missing profile name.
- Unknown keys.
- Empty arrays for `*_any` constraints.
- Zero or negative dimensions, sample rates, channels, sizes, or duration bounds.
- Non-finite duration values.
- Invalid, zero-denominator, or non-positive frame-rate rationals.
- Minimum duration greater than maximum duration.
- A profile that contains no actual requirement.

## Example failure

If a profile permits only width `1920` and the first video stream reports width `1280`, report `VIDEO_WIDTH_NOT_ALLOWED`, expected `[1920]`, actual `1280`, with a direct export-setting remediation hint.
