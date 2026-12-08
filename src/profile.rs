use crate::error::ProfileError;
use crate::model::Rational;
use serde::Deserialize;
use std::path::Path;

/// Supported TOML profile schema version for OutSpec v0.1.
pub const PROFILE_SCHEMA_VERSION: u32 = 1;

/// Validated delivery profile ready for deterministic media validation.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub schema_version: u32,
    pub name: String,
    pub description: Option<String>,
    pub file: Option<FileRules>,
    pub video: Option<VideoRules>,
    pub audio: Option<AudioRules>,
}

/// Validated `[file]` delivery constraints.
#[derive(Debug, Clone, PartialEq)]
pub struct FileRules {
    pub format_tokens_any: Option<Vec<String>>,
    pub min_duration_seconds: Option<f64>,
    pub max_duration_seconds: Option<f64>,
    pub max_size_bytes: Option<u64>,
}

/// Validated `[video]` delivery constraints.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoRules {
    pub required: bool,
    pub codecs_any: Option<Vec<String>>,
    pub widths_any: Option<Vec<u32>>,
    pub heights_any: Option<Vec<u32>>,
    pub frame_rates_any: Option<Vec<Rational>>,
}

/// Validated `[audio]` delivery constraints.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioRules {
    pub required: bool,
    pub codecs_any: Option<Vec<String>>,
    pub sample_rates_hz_any: Option<Vec<u32>>,
    pub channels_any: Option<Vec<u32>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProfile {
    schema_version: Option<i64>,
    name: Option<String>,
    description: Option<String>,
    file: Option<RawFileRules>,
    video: Option<RawVideoRules>,
    audio: Option<RawAudioRules>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFileRules {
    format_tokens_any: Option<Vec<String>>,
    min_duration_seconds: Option<f64>,
    max_duration_seconds: Option<f64>,
    max_size_bytes: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVideoRules {
    required: bool,
    codecs_any: Option<Vec<String>>,
    widths_any: Option<Vec<i64>>,
    heights_any: Option<Vec<i64>>,
    frame_rates_any: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAudioRules {
    required: bool,
    codecs_any: Option<Vec<String>>,
    sample_rates_hz_any: Option<Vec<i64>>,
    channels_any: Option<Vec<i64>>,
}

impl Profile {
    /// Loads and strictly validates a TOML delivery profile from disk.
    pub fn from_file(path: &Path) -> Result<Self, ProfileError> {
        let content = std::fs::read_to_string(path).map_err(|source| ProfileError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&content).map_err(|err| match err {
            ProfileError::Parse { message, .. } => ProfileError::Parse {
                path: Some(path.to_path_buf()),
                message,
            },
            other => other,
        })
    }

    /// Parses and strictly validates a TOML delivery profile from a string.
    pub fn from_toml_str(input: &str) -> Result<Self, ProfileError> {
        let raw: RawProfile = toml::from_str(input).map_err(|err| ProfileError::Parse {
            path: None,
            message: err.to_string(),
        })?;
        validate_raw_profile(raw)
    }
}

fn validate_raw_profile(raw: RawProfile) -> Result<Profile, ProfileError> {
    match raw.schema_version {
        Some(v) if v == i64::from(PROFILE_SCHEMA_VERSION) => {}
        found => {
            return Err(ProfileError::UnsupportedSchemaVersion {
                found,
                supported: PROFILE_SCHEMA_VERSION,
            });
        }
    }

    let name = match raw.name {
        Some(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => {
            return Err(ProfileError::Validation {
                field: "name".to_string(),
                message: "must be a non-empty string".to_string(),
            });
        }
    };

    let file = raw.file.map(validate_file_rules).transpose()?;
    let video = raw.video.map(validate_video_rules).transpose()?;
    let audio = raw.audio.map(validate_audio_rules).transpose()?;

    if file.is_none() && video.is_none() && audio.is_none() {
        return Err(ProfileError::Validation {
            field: "profile".to_string(),
            message: "must define at least one effective rule under [file], [video], or [audio]"
                .to_string(),
        });
    }

    Ok(Profile {
        schema_version: PROFILE_SCHEMA_VERSION,
        name,
        description: raw.description,
        file,
        video,
        audio,
    })
}

fn validate_file_rules(raw: RawFileRules) -> Result<FileRules, ProfileError> {
    let format_tokens_any = raw
        .format_tokens_any
        .map(|tokens| validate_format_tokens("file.format_tokens_any", tokens))
        .transpose()?;

    let min_duration_seconds = raw
        .min_duration_seconds
        .map(|v| validate_positive_finite_f64("file.min_duration_seconds", v))
        .transpose()?;

    let max_duration_seconds = raw
        .max_duration_seconds
        .map(|v| validate_positive_finite_f64("file.max_duration_seconds", v))
        .transpose()?;

    match (min_duration_seconds, max_duration_seconds) {
        (Some(min), Some(max)) if min > max => {
            return Err(ProfileError::Validation {
                field: "file.min_duration_seconds".to_string(),
                message: format!(
                    "minimum duration ({min}s) must not exceed maximum duration ({max}s)"
                ),
            });
        }
        _ => {}
    }

    let max_size_bytes = raw
        .max_size_bytes
        .map(|v| validate_positive_u64("file.max_size_bytes", v))
        .transpose()?;

    if format_tokens_any.is_none()
        && min_duration_seconds.is_none()
        && max_duration_seconds.is_none()
        && max_size_bytes.is_none()
    {
        return Err(ProfileError::Validation {
            field: "file".to_string(),
            message: "[file] table must contain at least one constraint".to_string(),
        });
    }

    Ok(FileRules {
        format_tokens_any,
        min_duration_seconds,
        max_duration_seconds,
        max_size_bytes,
    })
}

fn validate_video_rules(raw: RawVideoRules) -> Result<VideoRules, ProfileError> {
    let codecs_any = raw
        .codecs_any
        .map(|items| validate_normalized_strings("video.codecs_any", items))
        .transpose()?;
    let widths_any = raw
        .widths_any
        .map(|items| validate_positive_u32_list("video.widths_any", items))
        .transpose()?;
    let heights_any = raw
        .heights_any
        .map(|items| validate_positive_u32_list("video.heights_any", items))
        .transpose()?;
    let frame_rates_any = raw
        .frame_rates_any
        .map(|items| validate_frame_rates("video.frame_rates_any", items))
        .transpose()?;

    let has_constraints = codecs_any.is_some()
        || widths_any.is_some()
        || heights_any.is_some()
        || frame_rates_any.is_some();

    if !raw.required && !has_constraints {
        return Err(ProfileError::Validation {
            field: "video".to_string(),
            message: "[video] with required = false must specify at least one stream constraint"
                .to_string(),
        });
    }

    Ok(VideoRules {
        required: raw.required,
        codecs_any,
        widths_any,
        heights_any,
        frame_rates_any,
    })
}

fn validate_audio_rules(raw: RawAudioRules) -> Result<AudioRules, ProfileError> {
    let codecs_any = raw
        .codecs_any
        .map(|items| validate_normalized_strings("audio.codecs_any", items))
        .transpose()?;
    let sample_rates_hz_any = raw
        .sample_rates_hz_any
        .map(|items| validate_positive_u32_list("audio.sample_rates_hz_any", items))
        .transpose()?;
    let channels_any = raw
        .channels_any
        .map(|items| validate_positive_u32_list("audio.channels_any", items))
        .transpose()?;

    let has_constraints =
        codecs_any.is_some() || sample_rates_hz_any.is_some() || channels_any.is_some();

    if !raw.required && !has_constraints {
        return Err(ProfileError::Validation {
            field: "audio".to_string(),
            message: "[audio] with required = false must specify at least one stream constraint"
                .to_string(),
        });
    }

    Ok(AudioRules {
        required: raw.required,
        codecs_any,
        sample_rates_hz_any,
        channels_any,
    })
}

fn validate_format_tokens(field: &str, items: Vec<String>) -> Result<Vec<String>, ProfileError> {
    if items.is_empty() {
        return Err(ProfileError::Validation {
            field: field.to_string(),
            message: "allowed list must not be empty".to_string(),
        });
    }

    let mut normalized = Vec::with_capacity(items.len());
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            return Err(ProfileError::Validation {
                field: field.to_string(),
                message: "format token must not be empty or whitespace-only".to_string(),
            });
        }
        if trimmed.contains(',') {
            return Err(ProfileError::Validation {
                field: field.to_string(),
                message: format!(
                    "format token '{trimmed}' must not contain commas; list each token separately"
                ),
            });
        }
        normalized.push(trimmed.to_ascii_lowercase());
    }
    Ok(normalized)
}

fn validate_normalized_strings(
    field: &str,
    items: Vec<String>,
) -> Result<Vec<String>, ProfileError> {
    if items.is_empty() {
        return Err(ProfileError::Validation {
            field: field.to_string(),
            message: "allowed list must not be empty".to_string(),
        });
    }

    let mut normalized = Vec::with_capacity(items.len());
    for item in items {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            return Err(ProfileError::Validation {
                field: field.to_string(),
                message: "list entries must not be empty or whitespace-only".to_string(),
            });
        }
        normalized.push(trimmed.to_ascii_lowercase());
    }
    Ok(normalized)
}

fn validate_positive_u32_list(field: &str, items: Vec<i64>) -> Result<Vec<u32>, ProfileError> {
    if items.is_empty() {
        return Err(ProfileError::Validation {
            field: field.to_string(),
            message: "allowed list must not be empty".to_string(),
        });
    }

    let mut out = Vec::with_capacity(items.len());
    for value in items {
        if value <= 0 {
            return Err(ProfileError::Validation {
                field: field.to_string(),
                message: format!("all values must be positive integers; found {value}"),
            });
        }
        let converted = u32::try_from(value).map_err(|_| ProfileError::Validation {
            field: field.to_string(),
            message: format!("value {value} exceeds 32-bit unsigned integer limit"),
        })?;
        out.push(converted);
    }
    Ok(out)
}

fn validate_frame_rates(field: &str, items: Vec<String>) -> Result<Vec<Rational>, ProfileError> {
    if items.is_empty() {
        return Err(ProfileError::Validation {
            field: field.to_string(),
            message: "allowed list must not be empty".to_string(),
        });
    }

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let rational =
            Rational::parse_strict(&item).map_err(|message| ProfileError::Validation {
                field: field.to_string(),
                message,
            })?;
        out.push(rational);
    }
    Ok(out)
}

fn validate_positive_finite_f64(field: &str, value: f64) -> Result<f64, ProfileError> {
    if !value.is_finite() || value <= 0.0 {
        return Err(ProfileError::Validation {
            field: field.to_string(),
            message: format!("must be a finite positive number; found {value}"),
        });
    }
    Ok(value)
}

fn validate_positive_u64(field: &str, value: i64) -> Result<u64, ProfileError> {
    if value <= 0 {
        return Err(ProfileError::Validation {
            field: field.to_string(),
            message: format!("must be a positive integer; found {value}"),
        });
    }
    u64::try_from(value).map_err(|_| ProfileError::Validation {
        field: field.to_string(),
        message: format!("must be a positive integer; found {value}"),
    })
}
