use outspec::model::{
    FindingCode, MediaMetadata, Rational, StreamMetadata, StreamType, ValidationResult,
};
use outspec::profile::Profile;
use outspec::validate::validate;

fn standard_profile() -> Profile {
    let toml = r#"
schema_version = 1
name = "1080p Contract"

[file]
format_tokens_any = ["mp4"]
min_duration_seconds = 1.0
max_duration_seconds = 60.0
max_size_bytes = 10000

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
"#;
    Profile::from_toml_str(toml).expect("valid standard profile")
}

fn passing_media() -> MediaMetadata {
    MediaMetadata {
        file_size_bytes: 5000,
        format_tokens: Some(vec!["mov".to_string(), "mp4".to_string()]),
        duration_seconds: Some(10.0),
        streams: vec![
            StreamMetadata {
                index: 0,
                stream_type: StreamType::Video,
                codec_name: Some("h264".to_string()),
                width: Some(1920),
                height: Some(1080),
                avg_frame_rate: Rational::new(30000, 1001),
                sample_rate_hz: None,
                channels: None,
            },
            StreamMetadata {
                index: 1,
                stream_type: StreamType::Audio,
                codec_name: Some("aac".to_string()),
                width: None,
                height: None,
                avg_frame_rate: None,
                sample_rate_hz: Some(48000),
                channels: Some(2),
            },
        ],
    }
}

#[test]
fn passes_when_all_configured_rules_match() {
    let report = validate("sample.mp4", &standard_profile(), &passing_media());
    assert_eq!(report.result, ValidationResult::Pass);
    assert_eq!(report.summary.checks_failed, 0);
    assert_eq!(report.summary.checks_evaluated, 13);
    assert_eq!(report.summary.checks_passed, 13);
    assert!(report.findings.is_empty());
}

#[test]
fn duration_and_size_boundaries_are_inclusive() {
    let profile = standard_profile();
    let mut at_min = passing_media();
    at_min.duration_seconds = Some(1.0);
    at_min.file_size_bytes = 10000;
    assert_eq!(
        validate("min.mp4", &profile, &at_min).result,
        ValidationResult::Pass
    );

    let mut at_max = passing_media();
    at_max.duration_seconds = Some(60.0);
    assert_eq!(
        validate("max.mp4", &profile, &at_max).result,
        ValidationResult::Pass
    );
}

#[test]
fn reports_exact_finding_codes_for_every_rule_failure() {
    let profile = standard_profile();
    let media = MediaMetadata {
        file_size_bytes: 10001,
        format_tokens: Some(vec!["matroska".to_string()]),
        duration_seconds: Some(0.5),
        streams: vec![
            StreamMetadata {
                index: 0,
                stream_type: StreamType::Video,
                codec_name: Some("hevc".to_string()),
                width: Some(1280),
                height: Some(720),
                avg_frame_rate: Rational::new(2997, 100), // not equal to 30000/1001
                sample_rate_hz: None,
                channels: None,
            },
            StreamMetadata {
                index: 1,
                stream_type: StreamType::Audio,
                codec_name: Some("mp3".to_string()),
                width: None,
                height: None,
                avg_frame_rate: None,
                sample_rate_hz: Some(44100),
                channels: Some(1),
            },
        ],
    };

    let report = validate("bad.mkv", &profile, &media);
    assert_eq!(report.result, ValidationResult::Fail);
    let codes: Vec<FindingCode> = report.findings.iter().map(|f| f.code).collect();
    assert_eq!(
        codes,
        vec![
            FindingCode::FileFormatNotAllowed,
            FindingCode::FileDurationTooShort,
            FindingCode::FileTooLarge,
            FindingCode::VideoCodecNotAllowed,
            FindingCode::VideoWidthNotAllowed,
            FindingCode::VideoHeightNotAllowed,
            FindingCode::VideoFrameRateNotAllowed,
            FindingCode::AudioCodecNotAllowed,
            FindingCode::AudioSampleRateNotAllowed,
            FindingCode::AudioChannelCountNotAllowed,
        ]
    );

    // Also verify FILE_DURATION_TOO_LONG.
    let mut long_media = passing_media();
    long_media.duration_seconds = Some(60.1);
    let long_report = validate("long.mp4", &profile, &long_media);
    assert_eq!(long_report.findings.len(), 1);
    assert_eq!(
        long_report.findings[0].code,
        FindingCode::FileDurationTooLong
    );
}

#[test]
fn reports_missing_required_streams_and_allows_absent_optional_streams() {
    let empty_streams = MediaMetadata {
        file_size_bytes: 100,
        format_tokens: Some(vec!["mp4".to_string()]),
        duration_seconds: Some(5.0),
        streams: vec![],
    };
    let report = validate("empty.mp4", &standard_profile(), &empty_streams);
    let codes: Vec<FindingCode> = report.findings.iter().map(|f| f.code).collect();
    assert_eq!(
        codes,
        vec![
            FindingCode::VideoStreamMissing,
            FindingCode::AudioStreamMissing
        ]
    );

    let optional_profile = Profile::from_toml_str(
        r#"
schema_version = 1
name = "Optional Streams"
[video]
required = false
widths_any = [1920]
[audio]
required = false
channels_any = [2]
"#,
    )
    .expect("optional profile");

    let optional_report = validate("empty.mp4", &optional_profile, &empty_streams);
    assert_eq!(optional_report.result, ValidationResult::Pass);
    assert!(optional_report.findings.is_empty());
}

#[test]
fn checks_every_stream_and_identifies_failing_second_audio_track() {
    let mut media = passing_media();
    media.streams.push(StreamMetadata {
        index: 2,
        stream_type: StreamType::Audio,
        codec_name: Some("aac".to_string()),
        width: None,
        height: None,
        avg_frame_rate: None,
        sample_rate_hz: Some(44100),
        channels: Some(2),
    });

    let report = validate("dual-audio.mp4", &standard_profile(), &media);
    assert_eq!(report.result, ValidationResult::Fail);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(
        report.findings[0].code,
        FindingCode::AudioSampleRateNotAllowed
    );
    assert_eq!(report.findings[0].target, "audio[2]");
    assert_eq!(report.findings[0].field, "audio[2].sample_rate");
}

#[test]
fn flags_missing_metadata_for_configured_rules_but_ignores_unconfigured_fields() {
    let media = MediaMetadata {
        file_size_bytes: 500,
        format_tokens: None,
        duration_seconds: None,
        streams: vec![StreamMetadata {
            index: 0,
            stream_type: StreamType::Video,
            codec_name: Some("h264".to_string()),
            width: None,
            height: None,
            avg_frame_rate: None,
            sample_rate_hz: None,
            channels: None,
        }],
    };

    let narrow_profile = Profile::from_toml_str(
        r#"
schema_version = 1
name = "Codec Only"
[video]
required = true
codecs_any = ["h264"]
"#,
    )
    .expect("narrow profile");

    let pass_report = validate("partial.mp4", &narrow_profile, &media);
    assert_eq!(pass_report.result, ValidationResult::Pass);

    let strict_profile = Profile::from_toml_str(
        r#"
schema_version = 1
name = "Needs Width And Format"
[file]
format_tokens_any = ["mp4"]
[video]
required = true
widths_any = [1920]
frame_rates_any = ["25/1"]
"#,
    )
    .expect("strict profile");

    let fail_report = validate("partial.mp4", &strict_profile, &media);
    assert_eq!(fail_report.result, ValidationResult::Fail);
    assert_eq!(fail_report.findings.len(), 3);
    assert!(
        fail_report
            .findings
            .iter()
            .all(|f| f.code == FindingCode::MetadataUnavailable && f.actual.is_null())
    );
}

#[test]
fn duration_findings_preserve_observed_precision_near_inclusive_boundaries() {
    let profile = standard_profile();
    let cases = [
        (
            0.999979,
            FindingCode::FileDurationTooShort,
            1.0,
            "0.999979s",
        ),
        (
            60.000021,
            FindingCode::FileDurationTooLong,
            60.0,
            "60.000021s",
        ),
    ];
    for (actual, code, bound, displayed) in cases {
        let mut media = passing_media();
        media.duration_seconds = Some(actual);
        let report = validate("boundary.mp4", &profile, &media);
        assert_eq!(report.result, ValidationResult::Fail);
        assert_eq!(report.findings.len(), 1);
        let finding = &report.findings[0];
        assert_eq!(finding.code, code);
        assert_eq!(finding.expected.as_f64(), Some(bound));
        assert_eq!(finding.actual.as_f64(), Some(actual));
        assert!(finding.message.contains(displayed), "{}", finding.message);
    }
}
