use crate::model::{
    Finding, FindingCode, MediaMetadata, REPORT_SCHEMA_VERSION, ReportProfile, ReportSummary,
    Severity, StreamMetadata, StreamType, ValidationReport, ValidationResult,
};
use crate::profile::{AudioRules, FileRules, Profile, VideoRules};
use serde_json::{Value, json};

/// Evaluates normalized media metadata against a validated delivery profile.
///
/// Pure and deterministic: performs no filesystem, subprocess, or I/O operations.
#[must_use]
pub fn validate(input_display: &str, profile: &Profile, media: &MediaMetadata) -> ValidationReport {
    let mut checks_evaluated: usize = 0;
    let mut findings: Vec<Finding> = Vec::new();

    if let Some(file_rules) = &profile.file {
        validate_file_rules(file_rules, media, &mut checks_evaluated, &mut findings);
    }

    if let Some(video_rules) = &profile.video {
        validate_video_rules(video_rules, media, &mut checks_evaluated, &mut findings);
    }

    if let Some(audio_rules) = &profile.audio {
        validate_audio_rules(audio_rules, media, &mut checks_evaluated, &mut findings);
    }

    let checks_failed = findings.len();
    let checks_passed = checks_evaluated.saturating_sub(checks_failed);
    let result = if checks_failed == 0 {
        ValidationResult::Pass
    } else {
        ValidationResult::Fail
    };

    ValidationReport {
        schema_version: REPORT_SCHEMA_VERSION,
        outspec_version: env!("CARGO_PKG_VERSION").to_string(),
        input: input_display.to_string(),
        profile: ReportProfile {
            name: profile.name.clone(),
            schema_version: profile.schema_version,
        },
        result,
        summary: ReportSummary {
            checks_evaluated,
            checks_passed,
            checks_failed,
        },
        findings,
    }
}

fn validate_file_rules(
    rules: &FileRules,
    media: &MediaMetadata,
    checks_evaluated: &mut usize,
    findings: &mut Vec<Finding>,
) {
    if let Some(allowed_tokens) = &rules.format_tokens_any {
        *checks_evaluated += 1;
        match &media.format_tokens {
            None => findings.push(metadata_unavailable(
                "file",
                "file.format_name",
                json!(allowed_tokens),
                "Container format metadata (format_name) is unavailable.",
                "Verify the input file is a valid media container and re-export in an allowed format.",
            )),
            Some(actual_tokens) => {
                let matched = actual_tokens
                    .iter()
                    .any(|actual| allowed_tokens.iter().any(|allowed| allowed == actual));
                if !matched {
                    findings.push(Finding {
                        code: FindingCode::FileFormatNotAllowed,
                        severity: Severity::Error,
                        target: "file".to_string(),
                        field: "file.format_name".to_string(),
                        expected: json!(allowed_tokens),
                        actual: json!(actual_tokens),
                        message: "Container format is not permitted by this profile.".to_string(),
                        remediation: format!(
                            "Remux or export the file into a container matching one of [{}], then validate again.",
                            allowed_tokens.join(", ")
                        ),
                    });
                }
            }
        }
    }

    if let Some(min_duration) = rules.min_duration_seconds {
        *checks_evaluated += 1;
        match media.duration_seconds {
            None => findings.push(metadata_unavailable(
                "file",
                "file.duration",
                json!(min_duration),
                "File duration metadata is unavailable.",
                "Ensure the container writes valid duration metadata, then validate again.",
            )),
            Some(actual) if actual < min_duration => findings.push(Finding {
                code: FindingCode::FileDurationTooShort,
                severity: Severity::Error,
                target: "file".to_string(),
                field: "file.duration".to_string(),
                expected: json!(min_duration),
                actual: json!(actual),
                message: format!(
                    "File duration ({actual:.3}s) is shorter than the minimum allowed ({min_duration}s)."
                ),
                remediation: format!(
                    "Provide a media export at least {min_duration} seconds long, then validate again."
                ),
            }),
            Some(_) => {}
        }
    }

    if let Some(max_duration) = rules.max_duration_seconds {
        *checks_evaluated += 1;
        match media.duration_seconds {
            None => findings.push(metadata_unavailable(
                "file",
                "file.duration",
                json!(max_duration),
                "File duration metadata is unavailable.",
                "Ensure the container writes valid duration metadata, then validate again.",
            )),
            Some(actual) if actual > max_duration => findings.push(Finding {
                code: FindingCode::FileDurationTooLong,
                severity: Severity::Error,
                target: "file".to_string(),
                field: "file.duration".to_string(),
                expected: json!(max_duration),
                actual: json!(actual),
                message: format!(
                    "File duration ({actual:.3}s) exceeds the maximum allowed ({max_duration}s)."
                ),
                remediation: format!(
                    "Trim the media export to at most {max_duration} seconds, then validate again."
                ),
            }),
            Some(_) => {}
        }
    }

    if let Some(max_size) = rules.max_size_bytes {
        *checks_evaluated += 1;
        if media.file_size_bytes > max_size {
            findings.push(Finding {
                code: FindingCode::FileTooLarge,
                severity: Severity::Error,
                target: "file".to_string(),
                field: "file.size_bytes".to_string(),
                expected: json!(max_size),
                actual: json!(media.file_size_bytes),
                message: format!(
                    "File size ({} bytes) exceeds the maximum allowed ({max_size} bytes).",
                    media.file_size_bytes
                ),
                remediation: format!(
                    "Reduce bitrate or file size so the export is at most {max_size} bytes, then validate again."
                ),
            });
        }
    }
}

fn validate_video_rules(
    rules: &VideoRules,
    media: &MediaMetadata,
    checks_evaluated: &mut usize,
    findings: &mut Vec<Finding>,
) {
    let video_streams: Vec<&StreamMetadata> = media
        .streams
        .iter()
        .filter(|s| s.stream_type == StreamType::Video)
        .collect();

    if rules.required {
        *checks_evaluated += 1;
        if video_streams.is_empty() {
            findings.push(Finding {
                code: FindingCode::VideoStreamMissing,
                severity: Severity::Error,
                target: "video".to_string(),
                field: "video".to_string(),
                expected: json!(true),
                actual: json!(false),
                message: "Profile requires at least one video stream, but none was found."
                    .to_string(),
                remediation: "Export the file with a video stream enabled, then validate again."
                    .to_string(),
            });
        }
    }

    for stream in video_streams {
        let target = format!("video[{}]", stream.index);

        if let Some(allowed_codecs) = &rules.codecs_any {
            *checks_evaluated += 1;
            let field = format!("{target}.codec_name");
            match &stream.codec_name {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(allowed_codecs),
                    "Video codec metadata is unavailable.",
                    "Re-export the video stream with an allowed codec so stream metadata is present.",
                )),
                Some(actual) if !allowed_codecs.iter().any(|c| c == actual) => {
                    findings.push(Finding {
                        code: FindingCode::VideoCodecNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(allowed_codecs),
                        actual: json!(actual),
                        message: "Video codec is not permitted by this profile.".to_string(),
                        remediation: format!(
                            "Encode the video stream using one of [{}], then validate again.",
                            allowed_codecs.join(", ")
                        ),
                    });
                }
                Some(_) => {}
            }
        }

        if let Some(allowed_widths) = &rules.widths_any {
            *checks_evaluated += 1;
            let field = format!("{target}.width");
            match stream.width {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(allowed_widths),
                    "Video width metadata is unavailable.",
                    "Re-export the video stream with standard dimension metadata.",
                )),
                Some(actual) if !allowed_widths.contains(&actual) => {
                    findings.push(Finding {
                        code: FindingCode::VideoWidthNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(allowed_widths),
                        actual: json!(actual),
                        message: "Video width is not permitted by this profile.".to_string(),
                        remediation: format!(
                            "Export the video stream at an allowed width ({}), then validate again.",
                            format_u32_list(allowed_widths)
                        ),
                    });
                }
                Some(_) => {}
            }
        }

        if let Some(allowed_heights) = &rules.heights_any {
            *checks_evaluated += 1;
            let field = format!("{target}.height");
            match stream.height {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(allowed_heights),
                    "Video height metadata is unavailable.",
                    "Re-export the video stream with standard dimension metadata.",
                )),
                Some(actual) if !allowed_heights.contains(&actual) => {
                    findings.push(Finding {
                        code: FindingCode::VideoHeightNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(allowed_heights),
                        actual: json!(actual),
                        message: "Video height is not permitted by this profile.".to_string(),
                        remediation: format!(
                            "Export the video stream at an allowed height ({}), then validate again.",
                            format_u32_list(allowed_heights)
                        ),
                    });
                }
                Some(_) => {}
            }
        }

        if let Some(allowed_rates) = &rules.frame_rates_any {
            *checks_evaluated += 1;
            let field = format!("{target}.avg_frame_rate");
            let expected_strings: Vec<String> =
                allowed_rates.iter().map(ToString::to_string).collect();
            match stream.avg_frame_rate {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(expected_strings),
                    "Video average frame rate (avg_frame_rate) is unavailable or invalid.",
                    "Re-export the video stream with valid frame-rate timing metadata.",
                )),
                Some(actual) if !allowed_rates.contains(&actual) => {
                    findings.push(Finding {
                        code: FindingCode::VideoFrameRateNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(expected_strings),
                        actual: json!(actual.to_string()),
                        message: "Video average frame rate is not permitted by this profile."
                            .to_string(),
                        remediation: format!(
                            "Export the video stream at one of [{}], then validate again.",
                            expected_strings.join(", ")
                        ),
                    });
                }
                Some(_) => {}
            }
        }
    }
}

fn validate_audio_rules(
    rules: &AudioRules,
    media: &MediaMetadata,
    checks_evaluated: &mut usize,
    findings: &mut Vec<Finding>,
) {
    let audio_streams: Vec<&StreamMetadata> = media
        .streams
        .iter()
        .filter(|s| s.stream_type == StreamType::Audio)
        .collect();

    if rules.required {
        *checks_evaluated += 1;
        if audio_streams.is_empty() {
            findings.push(Finding {
                code: FindingCode::AudioStreamMissing,
                severity: Severity::Error,
                target: "audio".to_string(),
                field: "audio".to_string(),
                expected: json!(true),
                actual: json!(false),
                message: "Profile requires at least one audio stream, but none was found."
                    .to_string(),
                remediation: "Export the file with an audio stream enabled, then validate again."
                    .to_string(),
            });
        }
    }

    for stream in audio_streams {
        let target = format!("audio[{}]", stream.index);

        if let Some(allowed_codecs) = &rules.codecs_any {
            *checks_evaluated += 1;
            let field = format!("{target}.codec_name");
            match &stream.codec_name {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(allowed_codecs),
                    "Audio codec metadata is unavailable.",
                    "Re-export the audio stream with an allowed codec so stream metadata is present.",
                )),
                Some(actual) if !allowed_codecs.iter().any(|c| c == actual) => {
                    findings.push(Finding {
                        code: FindingCode::AudioCodecNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(allowed_codecs),
                        actual: json!(actual),
                        message: "Audio codec is not permitted by this profile.".to_string(),
                        remediation: format!(
                            "Encode the audio stream using one of [{}], then validate again.",
                            allowed_codecs.join(", ")
                        ),
                    });
                }
                Some(_) => {}
            }
        }

        if let Some(allowed_rates) = &rules.sample_rates_hz_any {
            *checks_evaluated += 1;
            let field = format!("{target}.sample_rate");
            match stream.sample_rate_hz {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(allowed_rates),
                    "Audio sample rate metadata is unavailable.",
                    "Re-export the audio stream with standard sample-rate metadata.",
                )),
                Some(actual) if !allowed_rates.contains(&actual) => {
                    findings.push(Finding {
                        code: FindingCode::AudioSampleRateNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(allowed_rates),
                        actual: json!(actual),
                        message: "Audio sample rate is not permitted by this profile.".to_string(),
                        remediation: format!(
                            "Resample the audio stream to an allowed rate ({} Hz), then validate again.",
                            format_u32_list(allowed_rates)
                        ),
                    });
                }
                Some(_) => {}
            }
        }

        if let Some(allowed_channels) = &rules.channels_any {
            *checks_evaluated += 1;
            let field = format!("{target}.channels");
            match stream.channels {
                None => findings.push(metadata_unavailable(
                    &target,
                    &field,
                    json!(allowed_channels),
                    "Audio channel count metadata is unavailable.",
                    "Re-export the audio stream with standard channel metadata.",
                )),
                Some(actual) if !allowed_channels.contains(&actual) => {
                    findings.push(Finding {
                        code: FindingCode::AudioChannelCountNotAllowed,
                        severity: Severity::Error,
                        target: target.clone(),
                        field,
                        expected: json!(allowed_channels),
                        actual: json!(actual),
                        message: "Audio channel count is not permitted by this profile."
                            .to_string(),
                        remediation: format!(
                            "Mix or export the audio stream with an allowed channel count ({}), then validate again.",
                            format_u32_list(allowed_channels)
                        ),
                    });
                }
                Some(_) => {}
            }
        }
    }
}

fn metadata_unavailable(
    target: &str,
    field: &str,
    expected: Value,
    message: &str,
    remediation: &str,
) -> Finding {
    Finding {
        code: FindingCode::MetadataUnavailable,
        severity: Severity::Error,
        target: target.to_string(),
        field: field.to_string(),
        expected,
        actual: Value::Null,
        message: message.to_string(),
        remediation: remediation.to_string(),
    }
}

fn format_u32_list(values: &[u32]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
