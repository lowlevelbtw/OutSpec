use outspec::cli::{run, run_with_ffprobe};
use outspec::error::{ExitCode, ReportError};
use outspec::report::write_report_to_file;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

static TEMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "outspec-test-{label}-{}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp test dir");
        Self { path: dir }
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

#[test]
fn help_and_version_return_exit_code_zero() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(run(["outspec", "--help"], &mut out, &mut err), ExitCode::Pass);
    assert!(String::from_utf8_lossy(&out).contains("check"));
    assert!(err.is_empty());

    let mut out = Vec::new();
    let mut err = Vec::new();
    assert_eq!(
        run(["outspec", "--version"], &mut out, &mut err),
        ExitCode::Pass
    );
    assert!(String::from_utf8_lossy(&out).contains(env!("CARGO_PKG_VERSION")));
    assert!(err.is_empty());
}

#[test]
fn invalid_cli_arguments_return_exit_code_two() {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(["outspec", "check", "--unknown-flag"], &mut out, &mut err);
    assert_eq!(code, ExitCode::UsageOrProfile);
    assert!(out.is_empty());
    assert!(!err.is_empty());
}

#[test]
fn missing_or_invalid_profile_returns_exit_code_two() {
    let dir = TempDir::new("bad-profile");
    let bad_profile = dir.path().join("bad profile.toml");
    fs::write(&bad_profile, "schema_version = 99\nname = \"Bad\"\n").expect("write profile");

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(
        [
            "outspec",
            "check",
            "dummy.mp4",
            "--profile",
            bad_profile.to_str().unwrap(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, ExitCode::UsageOrProfile);
    assert!(out.is_empty());
    assert!(String::from_utf8_lossy(&err).contains("schema_version"));
}

#[test]
fn missing_input_file_returns_exit_code_three() {
    let dir = TempDir::new("missing-input");
    let profile = dir.path().join("valid.toml");
    fs::write(
        &profile,
        "schema_version = 1\nname = \"Size\"\n[file]\nmax_size_bytes = 1000\n",
    )
    .expect("write profile");

    let missing = dir.path().join("does not exist.mp4");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run(
        [
            "outspec",
            "check",
            missing.to_str().unwrap(),
            "--profile",
            profile.to_str().unwrap(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(code, ExitCode::Inspection);
    assert!(String::from_utf8_lossy(&err).contains("not found"));
}

#[test]
fn missing_ffprobe_executable_returns_exit_code_three_with_guidance() {
    let dir = TempDir::new("missing-ffprobe");
    let profile = dir.path().join("valid.toml");
    let input = dir.path().join("clip with spaces 日本語.mp4");
    fs::write(
        &profile,
        "schema_version = 1\nname = \"Size\"\n[file]\nmax_size_bytes = 1000\n",
    )
    .expect("write profile");
    fs::write(&input, b"not-a-real-media-file").expect("write input");

    let before_meta = fs::metadata(&input).expect("meta before");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = run_with_ffprobe(
        [
            "outspec",
            "check",
            input.to_str().unwrap(),
            "--profile",
            profile.to_str().unwrap(),
        ],
        Path::new("definitely-nonexistent-ffprobe-binary-outspec"),
        Duration::from_secs(5),
        &mut out,
        &mut err,
    );

    assert_eq!(code, ExitCode::Inspection);
    assert!(String::from_utf8_lossy(&err).contains("PATH"));

    // Verify input media was not modified.
    let after_meta = fs::metadata(&input).expect("meta after");
    assert_eq!(before_meta.len(), after_meta.len());
    assert_eq!(
        before_meta.modified().ok(),
        after_meta.modified().ok()
    );
}

#[test]
fn output_writer_refuses_overwrite_and_input_or_profile_collision() {
    let dir = TempDir::new("output-safety");
    let input = dir.path().join("input.mp4");
    let profile = dir.path().join("profile.toml");
    let existing = dir.path().join("report.json");
    let fresh = dir.path().join("fresh report.json");

    fs::write(&input, b"media").expect("write input");
    fs::write(&profile, b"profile").expect("write profile");
    fs::write(&existing, b"old").expect("write existing");

    assert!(matches!(
        write_report_to_file(&input, &input, &profile, "{}"),
        Err(ReportError::OutputCollidesWithInput { .. })
    ));
    assert!(matches!(
        write_report_to_file(&profile, &input, &profile, "{}"),
        Err(ReportError::OutputCollidesWithProfile { .. })
    ));
    assert!(matches!(
        write_report_to_file(&existing, &input, &profile, "{}"),
        Err(ReportError::OutputExists { .. })
    ));

    write_report_to_file(&fresh, &input, &profile, "{}\n").expect("fresh output succeeds");
    assert_eq!(fs::read_to_string(&fresh).unwrap(), "{}\n");
    assert_eq!(fs::read(&input).unwrap(), b"media");
    assert_eq!(fs::read(&profile).unwrap(), b"profile");
}
