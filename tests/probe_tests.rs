use outspec::error::ProbeError;
use outspec::model::{Rational, StreamType, ValidationResult};
use outspec::probe::{
    MAX_STDERR_BYTES, MAX_STDOUT_BYTES, build_ffprobe_args, parse_ffprobe_json,
    probe_file_with_config,
};
use outspec::profile::Profile;
use outspec::validate::validate;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        loop {
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "outspec-probe-test-{label}-{}-{id}",
                std::process::id()
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return Self { path: dir },
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create unique temp test dir: {error}"),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

static PROBE_HELPER_BINARY: OnceLock<PathBuf> = OnceLock::new();

fn probe_helper_binary() -> &'static Path {
    PROBE_HELPER_BINARY
        .get_or_init(|| {
            let directory =
                std::env::temp_dir().join(format!("outspec-probe-helper-{}", std::process::id()));
            fs::create_dir_all(&directory).expect("create probe helper build directory");

            let executable_name = if cfg!(windows) {
                "outspec-probe-helper.exe"
            } else {
                "outspec-probe-helper"
            };
            let output = directory.join(executable_name);
            let source = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests")
                .join("fixtures")
                .join("probe_process_helper.rs");
            let status = Command::new("rustc")
                .arg("--edition=2024")
                .arg(source)
                .arg("-o")
                .arg(&output)
                .status()
                .expect("compile native probe process fixture");
            assert!(status.success(), "rustc failed to compile probe helper");
            output
        })
        .as_path()
}

fn write_test_executable(dir: &Path, name: &str) -> PathBuf {
    let executable_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    let path = dir.join(executable_name);
    let staging_path = dir.join(format!("{name}.staging"));
    fs::copy(probe_helper_binary(), &staging_path).expect("copy native probe fixture executable");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&staging_path)
            .expect("probe fixture metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&staging_path, permissions).expect("set probe fixture executable mode");
    }

    fs::rename(&staging_path, &path).expect("publish native probe fixture executable");

    // Some Linux filesystems can briefly return ETXTBSY immediately after a file
    // is copied into place. Preflight the executable before the test invokes it.
    for _ in 0..20 {
        match Command::new(&path).arg("--outspec-preflight").status() {
            Ok(status) if status.success() => return path,
            Ok(status) => panic!("probe fixture preflight failed with {status}"),
            Err(error) if error.raw_os_error() == Some(26) => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => panic!("probe fixture failed to launch during preflight: {error}"),
        }
    }

    panic!("probe fixture remained text-busy after 20 preflight attempts");
}

#[test]
fn builds_discrete_ffprobe_args_preserving_spaces_and_unicode() {
    let path = Path::new("deliveries/final export 日本語.mp4");
    let args = build_ffprobe_args(path);
    assert_eq!(
        args,
        vec![
            OsString::from("-v"),
            OsString::from("error"),
            OsString::from("-show_format"),
            OsString::from("-show_streams"),
            OsString::from("-of"),
            OsString::from("json"),
            OsString::from("-i"),
            OsString::from("deliveries/final export 日本語.mp4"),
        ]
    );
}

#[test]
fn normalizes_typical_video_and_audio_ffprobe_json() {
    let raw = r#"{
        "format": {
            "format_name": "mov, MP4 , m4a,3gp,3g2,mj2",
            "duration": "12.500000"
        },
        "streams": [
            {
                "index": 0,
                "codec_type": "video",
                "codec_name": "H264",
                "width": 1920,
                "height": 1080,
                "avg_frame_rate": "30000/1001"
            },
            {
                "index": 1,
                "codec_type": "audio",
                "codec_name": "AAC",
                "sample_rate": "48000",
                "channels": 2,
                "avg_frame_rate": "0/0"
            }
        ]
    }"#;

    let media = parse_ffprobe_json(raw, 4096).expect("valid ffprobe json");
    assert_eq!(media.file_size_bytes, 4096);
    assert_eq!(
        media.format_tokens,
        Some(vec![
            "mov".to_string(),
            "mp4".to_string(),
            "m4a".to_string(),
            "3gp".to_string(),
            "3g2".to_string(),
            "mj2".to_string(),
        ])
    );
    assert_eq!(media.duration_seconds, Some(12.5));
    assert_eq!(media.streams.len(), 2);

    let v = &media.streams[0];
    assert_eq!(v.index, 0);
    assert_eq!(v.stream_type, StreamType::Video);
    assert_eq!(v.codec_name.as_deref(), Some("h264"));
    assert_eq!(v.width, Some(1920));
    assert_eq!(v.height, Some(1080));
    assert_eq!(v.avg_frame_rate, Rational::new(30000, 1001));

    let a = &media.streams[1];
    assert_eq!(a.index, 1);
    assert_eq!(a.stream_type, StreamType::Audio);
    assert_eq!(a.codec_name.as_deref(), Some("aac"));
    assert_eq!(a.sample_rate_hz, Some(48000));
    assert_eq!(a.channels, Some(2));
    assert_eq!(a.avg_frame_rate, None);
}

#[test]
fn preserves_audio_only_video_only_multi_stream_and_other_stream_types() {
    let raw = r#"{
        "format": { "format_name": "matroska,webm", "duration": "30.0" },
        "streams": [
            { "index": 0, "codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080, "avg_frame_rate": "25/1" },
            { "index": 2, "codec_type": "audio", "codec_name": "aac", "sample_rate": "48000", "channels": 2 },
            { "index": 3, "codec_type": "subtitle", "codec_name": "subrip" },
            { "index": 5, "codec_type": "data", "codec_name": "bin_data" },
            { "index": 7, "codec_type": "audio", "codec_name": "opus", "sample_rate": "48000", "channels": 6 }
        ]
    }"#;

    let media = parse_ffprobe_json(raw, 1024).expect("multi-stream json");
    assert_eq!(media.streams.len(), 5);
    assert_eq!(media.streams[0].index, 0);
    assert_eq!(media.streams[1].index, 2);
    assert_eq!(
        media.streams[2].stream_type,
        StreamType::Other("subtitle".to_string())
    );
    assert_eq!(
        media.streams[3].stream_type,
        StreamType::Other("data".to_string())
    );
    assert_eq!(media.streams[4].index, 7);
    assert_eq!(media.streams[4].stream_type, StreamType::Audio);
}

#[test]
fn attached_cover_art_does_not_count_as_delivery_video() {
    let raw = r#"{"streams":[{"index":0,"codec_type":"audio","codec_name":"aac"},
        {"index":2,"codec_type":"video","codec_name":"mjpeg","width":64,"height":64,
         "disposition":{"attached_pic":1}}]}"#;
    let media = parse_ffprobe_json(raw, 1024).expect("valid cover art metadata");
    assert_eq!(media.streams[0].stream_type, StreamType::Audio);
    assert_eq!(
        media.streams[1].stream_type,
        StreamType::Other("attached_pic".to_string())
    );
    assert_eq!(media.streams[1].index, 2);
    assert_eq!(media.streams[1].codec_name.as_deref(), Some("mjpeg"));
    let required = Profile::from_toml_str(
        "schema_version = 1\nname = 'Video required'\n[video]\nrequired = true\n",
    )
    .expect("valid required video profile");
    let report = validate("cover.m4a", &required, &media);
    assert_eq!(report.result, ValidationResult::Fail);
    assert_eq!(report.summary.checks_evaluated, 1);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].code.as_str(), "VIDEO_STREAM_MISSING");
    let optional = Profile::from_toml_str(
        "schema_version = 1\nname = 'Optional video'\n[video]\nrequired = false\ncodecs_any = ['h264']\n",
    ).expect("valid optional video profile");
    let report = validate("cover.m4a", &optional, &media);
    assert_eq!(report.result, ValidationResult::Pass);
    assert_eq!(report.summary.checks_evaluated, 0);
}

#[test]
fn attached_cover_art_does_not_mask_or_fail_real_video_tracks() {
    let raw = r#"{"streams":[
        {"index":1,"codec_type":"video","codec_name":"h264","disposition":{"attached_pic":0}},
        {"index":2,"codec_type":"video","codec_name":"mjpeg","disposition":{"attached_pic":1}},
        {"index":4,"codec_type":"video","codec_name":"hevc","disposition":{"still_image":1}},
        {"index":5,"codec_type":"video","codec_name":"h264","disposition":{"attached_pic":"not-a-number"}},
        {"index":6,"codec_type":"video","codec_name":"h264"},
        {"index":7,"codec_type":"attachment","codec_name":"ttf"}]}"#;
    let media = parse_ffprobe_json(raw, 1024).expect("valid mixed stream metadata");
    assert_eq!(
        media
            .streams
            .iter()
            .filter(|s| s.stream_type == StreamType::Video)
            .map(|s| s.index)
            .collect::<Vec<_>>(),
        vec![1, 4, 5, 6]
    );
    assert_eq!(
        media.streams[5].stream_type,
        StreamType::Other("attachment".to_string())
    );
    let profile = Profile::from_toml_str(
        "schema_version = 1\nname = 'H264 video'\n[video]\nrequired = true\ncodecs_any = ['h264']\n",
    ).expect("valid video codec profile");
    let report = validate("mixed.mp4", &profile, &media);
    assert_eq!(report.result, ValidationResult::Fail);
    assert_eq!(report.summary.checks_evaluated, 5);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].target, "video[4]");
    assert_eq!(report.findings[0].code.as_str(), "VIDEO_CODEC_NOT_ALLOWED");
}

#[test]
fn handles_missing_null_and_malformed_optional_fields_without_panicking() {
    let raw = r#"{
        "format": {
            "format_name": " , , ",
            "duration": "N/A"
        },
        "streams": [
            {
                "index": 0,
                "codec_type": "video",
                "codec_name": null,
                "width": 0,
                "height": "not-a-number",
                "avg_frame_rate": "0/0"
            },
            {
                "index": 1,
                "codec_type": "audio",
                "sample_rate": -48000,
                "channels": null
            }
        ]
    }"#;

    let media = parse_ffprobe_json(raw, 500).expect("defensive parse should succeed");
    assert_eq!(media.format_tokens, None);
    assert_eq!(media.duration_seconds, None);
    assert_eq!(media.streams.len(), 2);

    assert_eq!(media.streams[0].codec_name, None);
    assert_eq!(media.streams[0].width, None);
    assert_eq!(media.streams[0].height, None);
    assert_eq!(media.streams[0].avg_frame_rate, None);

    assert_eq!(media.streams[1].sample_rate_hz, None);
    assert_eq!(media.streams[1].channels, None);
}

#[test]
fn rejects_missing_null_non_array_and_malformed_streams_entries() {
    let invalid_cases = [
        "{}",
        r#"{"format": {"format_name": "mp4"}}"#,
        r#"{"streams": null}"#,
        r#"{"streams": {}}"#,
        r#"{"streams": "not-an-array"}"#,
        r#"{"streams": ["unexpected-non-object-entry"]}"#,
        r#"{"streams": [{"index": 0, "codec_type": "video"}, null]}"#,
    ];

    for raw in invalid_cases {
        assert!(
            matches!(
                parse_ffprobe_json(raw, 100),
                Err(ProbeError::InvalidJson { .. })
            ),
            "expected InvalidJson for structurally invalid streams payload: {raw}"
        );
    }
}

#[test]
fn preserves_valid_empty_streams_array_for_optional_stream_profiles() {
    let optional_profile = Profile::from_toml_str(
        r#"
schema_version = 1
name = "Optional Video Only"
[video]
required = false
widths_any = [1920]
"#,
    )
    .expect("valid optional profile");

    let empty_streams_json = r#"{"format": {"format_name": "mp4"}, "streams": []}"#;
    let media = parse_ffprobe_json(empty_streams_json, 256).expect("empty streams array is valid");
    assert!(media.streams.is_empty());

    let report = validate("empty.mp4", &optional_profile, &media);
    assert_eq!(report.result, ValidationResult::Pass);
    assert!(report.findings.is_empty());

    // Contrast: missing streams must fail parsing rather than passing an optional profile.
    assert!(matches!(
        parse_ffprobe_json(r#"{"format": {"format_name": "mp4"}}"#, 256),
        Err(ProbeError::InvalidJson { .. })
    ));
}

#[test]
fn rejects_malformed_or_non_object_json() {
    assert!(matches!(
        parse_ffprobe_json("{not valid json", 10),
        Err(ProbeError::InvalidJson { .. })
    ));
    assert!(matches!(
        parse_ffprobe_json("[1, 2, 3]", 10),
        Err(ProbeError::InvalidJson { .. })
    ));
}

#[test]
fn probe_process_handles_non_zero_exit_and_truncates_large_stderr() {
    let dir = TempDir::new("nonzero-stderr");
    let input = dir.path().join("media.mp4");
    fs::write(&input, b"dummy").expect("write dummy media");

    let bin = write_test_executable(dir.path(), "fail_probe");
    let err = probe_file_with_config(&bin, &input, Duration::from_secs(5))
        .expect_err("non-zero exit should fail");

    match err {
        ProbeError::NonZeroExit {
            code,
            stderr_excerpt,
        } => {
            assert_eq!(code, Some(7));
            assert!(stderr_excerpt.ends_with("... [truncated]"));
            assert!(stderr_excerpt.len() <= MAX_STDERR_BYTES + " ... [truncated]".len());
        }
        other => panic!("expected NonZeroExit, got {other:?}"),
    }
}

#[test]
fn probe_process_terminates_and_reaps_timed_out_child() {
    let dir = TempDir::new("timeout");
    let input = dir.path().join("media.mp4");
    fs::write(&input, b"dummy").expect("write dummy media");

    let bin = write_test_executable(dir.path(), "hang_probe");

    let start = Instant::now();
    let err = probe_file_with_config(&bin, &input, Duration::from_millis(150))
        .expect_err("hanging process should time out");
    let elapsed = start.elapsed();

    assert!(
        matches!(&err, ProbeError::Timeout { .. }),
        "expected Timeout, got {err:?}"
    );
    assert!(
        elapsed < Duration::from_secs(3),
        "expected prompt termination after timeout, took {elapsed:?}"
    );
}

#[test]
fn probe_process_rejects_stdout_exceeding_max_stdout_bytes() {
    let dir = TempDir::new("oversized-stdout");
    let input = dir.path().join("media.mp4");
    fs::write(&input, b"dummy").expect("write dummy media");

    let bin = write_test_executable(dir.path(), "big_stdout");

    let err = probe_file_with_config(&bin, &input, Duration::from_secs(10))
        .expect_err("oversized stdout should fail");

    assert!(
        matches!(
            err,
            ProbeError::OutputTooLarge {
                limit_bytes
            } if limit_bytes == MAX_STDOUT_BYTES
        ),
        "expected OutputTooLarge, got {err:?}"
    );
}

#[test]
fn ffprobe_args_mark_a_dash_prefixed_path_as_the_input() {
    let path = Path::new("-clip.mp4");
    let args = build_ffprobe_args(path);
    assert_eq!(args[args.len() - 2], OsString::from("-i"));
    assert_eq!(args[args.len() - 1], OsString::from("-clip.mp4"));
}

#[test]
fn temp_dirs_with_same_label_are_never_reused() {
    let first = TempDir::new("exclusive");
    let second = TempDir::new("exclusive");
    assert_ne!(first.path(), second.path());
}
