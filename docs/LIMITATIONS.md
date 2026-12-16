# Limitations and Scope Boundaries

OutSpec v0.1 is a **local, metadata-based media delivery validator**. Knowing what it does not verify is essential to using it honestly in production workflows.

## What OutSpec v0.1 Does NOT Verify

- **No full decode or frame/packet integrity checks:** Corrupted frames, truncated bitstreams, or decode errors inside valid container headers are not detected.
- **No visual or perceptual quality checks:** Does not evaluate compression artifacts, sharpness, color accuracy, HDR metadata, pixel format, or bit depth.
- **No audio signal analysis:** Does not measure LUFS loudness, true peak, clipping, silence, phase, or audio/video synchronization.
- **No subtitle verification:** Subtitle streams are recognized as non-A/V (`other`) streams; OutSpec does not validate subtitle language, OCR, or readability.
- **No platform certification:** Passing an OutSpec profile does not guarantee acceptance by any third-party platform or broadcaster.
- **No media modification or transcoding:** OutSpec is strictly read-only and never edits, repairs, converts, or uploads files.
- **No batch/recursive mode, profile inheritance, or stream-count limits:** v0.1 validates one local file against one self-contained profile.

## Metadata & Operational Caveats

- **External FFprobe dependency:** `ffprobe` must be installed and available on `PATH`.
- **Container `format_name` semantics:** FFprobe reports comma-separated demuxer names (e.g., `mov,mp4,m4a,3gp,3g2,mj2`), which do not uniquely identify every branded container variant.
- **Unavailable metadata:** Some containers or encoders omit fields such as `duration` or report `avg_frame_rate = "0/0"`. When a profile constrains an unavailable field, OutSpec reports `METADATA_UNAVAILABLE` rather than guessing or skipping the check.
- **Platform verification status:** CI builds/tests on Windows x86-64 and Linux x86-64. Synthetic real-FFprobe end-to-end smoke checks run on both native runner targets. macOS release support is deferred; no macOS binaries are distributed. Those tests do not replace customer-media validation or prove behavior for every codec/container combination.
- **Provisional project name:** **OutSpec** is a working name pending trademark and package-registry collision checks before public launch.
