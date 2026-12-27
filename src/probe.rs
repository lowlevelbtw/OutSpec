use crate::error::ProbeError;
use crate::model::{MediaMetadata, Rational, StreamMetadata, StreamType};
use serde_json::Value;
use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Default bounded execution timeout for a single FFprobe invocation.
pub const DEFAULT_FFPROBE_TIMEOUT: Duration = Duration::from_secs(30);

/// Maximum bytes retained from FFprobe stdout before treating output as oversized.
pub const MAX_STDOUT_BYTES: usize = 4 * 1024 * 1024;

/// Maximum bytes retained from FFprobe stderr for user-facing error diagnostics.
pub const MAX_STDERR_BYTES: usize = 4 * 1024;

const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Constructs discrete FFprobe CLI arguments without shell interpolation.
#[must_use]
pub fn build_ffprobe_args(input: &Path) -> Vec<OsString> {
    vec![
        OsString::from("-v"),
        OsString::from("error"),
        OsString::from("-show_format"),
        OsString::from("-show_streams"),
        OsString::from("-of"),
        OsString::from("json"),
        // Make the next argument unambiguously the input, even when its name begins with '-'.
        OsString::from("-i"),
        input.as_os_str().to_os_string(),
    ]
}

/// Inspects a local media file using `ffprobe` on `PATH` and the default timeout.
pub fn probe_file(input: &Path) -> Result<MediaMetadata, ProbeError> {
    probe_file_with_config(Path::new("ffprobe"), input, DEFAULT_FFPROBE_TIMEOUT)
}

/// Inspects a local media file using a specific FFprobe executable path and timeout.
pub fn probe_file_with_config(
    ffprobe_bin: &Path,
    input: &Path,
    timeout: Duration,
) -> Result<MediaMetadata, ProbeError> {
    let file_size_bytes = read_local_file_size(input)?;

    // On Unix, a relative filename such as "file:clip.wav" is a valid local path
    // but FFprobe interprets it as a URL. Prefix it without resolving symlinks.
    let probe_input = if cfg!(unix) && input.is_relative() {
        Path::new(".").join(input)
    } else {
        input.to_path_buf()
    };

    let mut child = Command::new(ffprobe_bin)
        .args(build_ffprobe_args(&probe_input))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| {
            if source.kind() == std::io::ErrorKind::NotFound {
                ProbeError::FfprobeNotFound {
                    executable: ffprobe_bin.to_path_buf(),
                }
            } else {
                ProbeError::SpawnFailed {
                    executable: ffprobe_bin.to_path_buf(),
                    source,
                }
            }
        })?;

    // Drain stdout and stderr concurrently so large output cannot deadlock the child process.
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let stdout_handle = thread::spawn(move || drain_bounded(stdout_pipe, MAX_STDOUT_BYTES));
    let stderr_handle = thread::spawn(move || drain_bounded(stderr_pipe, MAX_STDERR_BYTES));

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdout_handle.join();
                    let _ = stderr_handle.join();
                    return Err(ProbeError::Timeout { timeout });
                }
                thread::sleep(POLL_INTERVAL);
            }
            Err(source) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_handle.join();
                let _ = stderr_handle.join();
                return Err(ProbeError::SpawnFailed {
                    executable: ffprobe_bin.to_path_buf(),
                    source,
                });
            }
        }
    };

    let (stdout_bytes, stdout_truncated) =
        stdout_handle.join().unwrap_or_else(|_| (Vec::new(), false));
    let (stderr_bytes, stderr_truncated) =
        stderr_handle.join().unwrap_or_else(|_| (Vec::new(), false));

    if !status.success() {
        let mut excerpt = String::from_utf8_lossy(&stderr_bytes).trim().to_string();
        if stderr_truncated && !excerpt.is_empty() {
            excerpt.push_str(" ... [truncated]");
        }
        return Err(ProbeError::NonZeroExit {
            code: status.code(),
            stderr_excerpt: excerpt,
        });
    }

    if stdout_truncated {
        return Err(ProbeError::OutputTooLarge {
            limit_bytes: MAX_STDOUT_BYTES,
        });
    }

    let raw_json =
        String::from_utf8(stdout_bytes).map_err(|source| ProbeError::InvalidUtf8 { source })?;
    parse_ffprobe_json(&raw_json, file_size_bytes)
}

/// Parses FFprobe JSON output into OutSpec's normalized media model.
///
/// Requires a top-level object with a `streams` array of stream objects.
/// Missing, null, or unexpectedly typed optional fields remain `None` rather than panicking.
pub fn parse_ffprobe_json(
    raw_json: &str,
    file_size_bytes: u64,
) -> Result<MediaMetadata, ProbeError> {
    let root: Value = serde_json::from_str(raw_json).map_err(|err| ProbeError::InvalidJson {
        message: err.to_string(),
    })?;

    let root_obj = root.as_object().ok_or_else(|| ProbeError::InvalidJson {
        message: "top-level FFprobe JSON value must be an object".to_string(),
    })?;

    let format_obj = root_obj.get("format").and_then(Value::as_object);
    let format_tokens = format_obj
        .and_then(|obj| obj.get("format_name"))
        .and_then(Value::as_str)
        .and_then(tokenize_format_name);

    let duration_seconds = format_obj
        .and_then(|obj| obj.get("duration"))
        .and_then(parse_non_negative_f64);

    let raw_streams = root_obj
        .get("streams")
        .and_then(Value::as_array)
        .ok_or_else(|| ProbeError::InvalidJson {
            message: "FFprobe JSON must contain a 'streams' array".to_string(),
        })?;

    let mut streams = Vec::with_capacity(raw_streams.len());
    for (position, entry) in raw_streams.iter().enumerate() {
        let obj = entry.as_object().ok_or_else(|| ProbeError::InvalidJson {
            message: format!("FFprobe JSON stream entry at position {position} must be an object"),
        })?;
        streams.push(normalize_stream(obj, position));
    }

    Ok(MediaMetadata {
        file_size_bytes,
        format_tokens,
        duration_seconds,
        streams,
    })
}

fn read_local_file_size(input: &Path) -> Result<u64, ProbeError> {
    let metadata = std::fs::metadata(input).map_err(|source| {
        if source.kind() == std::io::ErrorKind::NotFound {
            ProbeError::InputNotFound {
                path: input.to_path_buf(),
            }
        } else {
            ProbeError::InputMetadata {
                path: input.to_path_buf(),
                source,
            }
        }
    })?;

    if !metadata.is_file() {
        return Err(ProbeError::InputNotFile {
            path: input.to_path_buf(),
        });
    }

    Ok(metadata.len())
}

fn drain_bounded<R: Read>(pipe: Option<R>, limit: usize) -> (Vec<u8>, bool) {
    let Some(mut reader) = pipe else {
        return (Vec::new(), false);
    };

    let mut captured = Vec::new();
    let mut truncated = false;
    let mut buf = [0u8; 8192];

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if captured.len() < limit {
                    let remaining = limit - captured.len();
                    let take = remaining.min(n);
                    captured.extend_from_slice(&buf[..take]);
                    if n > remaining {
                        truncated = true;
                    }
                } else {
                    truncated = true;
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }

    (captured, truncated)
}

fn tokenize_format_name(raw: &str) -> Option<Vec<String>> {
    let tokens: Vec<String> = raw
        .split(',')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();

    if tokens.is_empty() {
        None
    } else {
        Some(tokens)
    }
}

fn normalize_stream(obj: &serde_json::Map<String, Value>, fallback_index: usize) -> StreamMetadata {
    let index = obj
        .get("index")
        .and_then(parse_usize)
        .unwrap_or(fallback_index);

    let stream_type = match obj.get("codec_type").and_then(Value::as_str) {
        Some(raw) => match raw.trim().to_ascii_lowercase().as_str() {
            // FFprobe exposes embedded cover art as video with an attached-picture
            // disposition. It is not a delivery video track.
            "video"
                if obj
                    .get("disposition")
                    .and_then(|disposition| disposition.get("attached_pic"))
                    .and_then(Value::as_u64)
                    == Some(1) =>
            {
                StreamType::Other("attached_pic".to_string())
            }
            "video" => StreamType::Video,
            "audio" => StreamType::Audio,
            other => StreamType::Other(other.to_string()),
        },
        None => StreamType::Other("unknown".to_string()),
    };

    let codec_name = obj
        .get("codec_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase);

    let width = obj.get("width").and_then(parse_positive_u32);
    let height = obj.get("height").and_then(parse_positive_u32);
    let avg_frame_rate = obj
        .get("avg_frame_rate")
        .and_then(Value::as_str)
        .and_then(Rational::parse_ffprobe);
    let sample_rate_hz = obj.get("sample_rate").and_then(parse_positive_u32);
    let channels = obj.get("channels").and_then(parse_positive_u32);

    StreamMetadata {
        index,
        stream_type,
        codec_name,
        width,
        height,
        avg_frame_rate,
        sample_rate_hz,
        channels,
    }
}

fn parse_usize(value: &Value) -> Option<usize> {
    if let Some(n) = value.as_u64() {
        return usize::try_from(n).ok();
    }
    if let Some(s) = value.as_str() {
        return s.trim().parse::<usize>().ok();
    }
    None
}

fn parse_positive_u32(value: &Value) -> Option<u32> {
    let parsed = if let Some(n) = value.as_u64() {
        u32::try_from(n).ok()
    } else if let Some(s) = value.as_str() {
        s.trim().parse::<u32>().ok()
    } else {
        None
    };
    parsed.filter(|&v| v > 0)
}

fn parse_non_negative_f64(value: &Value) -> Option<f64> {
    let parsed = if let Some(n) = value.as_f64() {
        Some(n)
    } else if let Some(s) = value.as_str() {
        s.trim().parse::<f64>().ok()
    } else {
        None
    };
    parsed.filter(|v| v.is_finite() && *v >= 0.0)
}
