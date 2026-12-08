use outspec::model::{MediaMetadata, Rational, StreamMetadata, StreamType};
use outspec::profile::Profile;
use outspec::report::{ReportFormat, render_report};
use outspec::validate::validate;
use serde_json::Value;

fn sample_failing_report() -> outspec::model::ValidationReport {
    let profile = Profile::from_toml_str(
        r#"
schema_version = 1
name = "Example 1080p Delivery"
[video]
required = true
widths_any = [1920]
"#,
    )
    .expect("profile");

    let media = MediaMetadata {
        file_size_bytes: 1234,
        format_tokens: Some(vec!["mp4".to_string()]),
        duration_seconds: Some(5.0),
        streams: vec![StreamMetadata {
            index: 0,
            stream_type: StreamType::Video,
            codec_name: Some("h264".to_string()),
            width: Some(1280),
            height: Some(720),
            avg_frame_rate: Rational::new(30, 1),
            sample_rate_hz: None,
            channels: None,
        }],
    };

    validate("clip.mp4", &profile, &media)
}

#[test]
fn json_report_matches_v1_schema_contract_and_has_no_ansi_noise() {
    let report = sample_failing_report();
    let json_text = render_report(&report, ReportFormat::Json).expect("json render");

    assert!(!json_text.contains("\x1b["));

    let parsed: Value = serde_json::from_str(&json_text).expect("valid JSON");
    assert_eq!(parsed["schema_version"], 1);
    assert_eq!(parsed["outspec_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(parsed["input"], "clip.mp4");
    assert_eq!(parsed["profile"]["name"], "Example 1080p Delivery");
    assert_eq!(parsed["profile"]["schema_version"], 1);
    assert_eq!(parsed["result"], "fail");
    assert_eq!(parsed["summary"]["checks_evaluated"], 2);
    assert_eq!(parsed["summary"]["checks_passed"], 1);
    assert_eq!(parsed["summary"]["checks_failed"], 1);

    let findings = parsed["findings"].as_array().expect("findings array");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["code"], "VIDEO_WIDTH_NOT_ALLOWED");
    assert_eq!(findings[0]["severity"], "error");
    assert_eq!(findings[0]["target"], "video[0]");
    assert_eq!(findings[0]["field"], "video[0].width");
    assert_eq!(findings[0]["expected"], serde_json::json!([1920]));
    assert_eq!(findings[0]["actual"], 1280);
    assert!(findings[0]["message"].as_str().is_some());
    assert!(findings[0]["remediation"].as_str().is_some());
}

#[test]
fn terminal_and_markdown_reports_include_summary_and_actionable_details() {
    let report = sample_failing_report();

    let terminal = render_report(&report, ReportFormat::Terminal).expect("terminal render");
    assert!(terminal.contains("FAIL"));
    assert!(terminal.contains("VIDEO_WIDTH_NOT_ALLOWED"));
    assert!(terminal.contains("video[0].width"));
    assert!(terminal.contains("1280"));
    assert!(terminal.contains("Fix:"));

    let markdown = render_report(&report, ReportFormat::Markdown).expect("markdown render");
    assert!(markdown.contains("# OutSpec Validation Report (FAIL)"));
    assert!(markdown.contains("Example 1080p Delivery"));
    assert!(markdown.contains("`VIDEO_WIDTH_NOT_ALLOWED`"));
    assert!(markdown.contains("`video[0].width`"));
}
