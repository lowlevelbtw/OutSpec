use serde::Serialize;
use std::fmt;

/// Current version of the JSON report contract.
pub const REPORT_SCHEMA_VERSION: u32 = 1;

/// Exact positive rational number reduced by GCD for frame-rate comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rational {
    num: u64,
    den: u64,
}

impl Rational {
    /// Creates a reduced positive rational. Returns `None` if either component is zero.
    #[must_use]
    pub const fn new(num: u64, den: u64) -> Option<Self> {
        if num == 0 || den == 0 {
            return None;
        }
        let divisor = gcd(num, den);
        Some(Self {
            num: num / divisor,
            den: den / divisor,
        })
    }

    /// Strictly parses a profile rational in `"positive_integer/positive_integer"` form.
    pub fn parse_strict(input: &str) -> Result<Self, String> {
        let mut parts = input.split('/');
        let Some(raw_num) = parts.next() else {
            return Err(format!("invalid rational '{input}': expected 'N/D'"));
        };
        let Some(raw_den) = parts.next() else {
            return Err(format!(
                "invalid rational '{input}': expected 'N/D' with a single '/' separator"
            ));
        };
        if parts.next().is_some() {
            return Err(format!(
                "invalid rational '{input}': expected a single '/' separator"
            ));
        }

        let num = parse_positive_ascii_u64(raw_num, input, "numerator")?;
        let den = parse_positive_ascii_u64(raw_den, input, "denominator")?;
        Self::new(num, den).ok_or_else(|| {
            format!("invalid rational '{input}': numerator and denominator must be positive")
        })
    }

    /// Parses an FFprobe rational string (for example `"30000/1001"`).
    /// Returns `None` for `"0/0"`, zero components, or malformed values.
    #[must_use]
    pub fn parse_ffprobe(input: &str) -> Option<Self> {
        Self::parse_strict(input.trim()).ok()
    }

    #[must_use]
    pub const fn numerator(self) -> u64 {
        self.num
    }

    #[must_use]
    pub const fn denominator(self) -> u64 {
        self.den
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

const fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let rem = a % b;
        a = b;
        b = rem;
    }
    a
}

fn parse_positive_ascii_u64(part: &str, full: &str, label: &str) -> Result<u64, String> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "invalid rational '{full}': {label} must be a positive integer"
        ));
    }
    let value = part
        .parse::<u64>()
        .map_err(|_| format!("invalid rational '{full}': {label} overflows 64-bit unsigned integer"))?;
    if value == 0 {
        return Err(format!(
            "invalid rational '{full}': {label} must be greater than zero"
        ));
    }
    Ok(value)
}

/// Normalized stream type extracted from FFprobe `codec_type`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamType {
    Video,
    Audio,
    Other(String),
}

/// Normalized metadata for a single media stream.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamMetadata {
    pub index: usize,
    pub stream_type: StreamType,
    pub codec_name: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub avg_frame_rate: Option<Rational>,
    pub sample_rate_hz: Option<u32>,
    pub channels: Option<u32>,
}

/// Normalized metadata for a local media file.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaMetadata {
    pub file_size_bytes: u64,
    pub format_tokens: Option<Vec<String>>,
    pub duration_seconds: Option<f64>,
    pub streams: Vec<StreamMetadata>,
}

/// Overall validation verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ValidationResult {
    Pass,
    Fail,
}

impl fmt::Display for ValidationResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pass => f.write_str("pass"),
            Self::Fail => f.write_str("fail"),
        }
    }
}

/// Severity of a validation finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
}

/// Stable machine-readable finding codes defined by the OutSpec v0.1 contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FindingCode {
    FileFormatNotAllowed,
    FileDurationTooShort,
    FileDurationTooLong,
    FileTooLarge,
    VideoStreamMissing,
    VideoCodecNotAllowed,
    VideoWidthNotAllowed,
    VideoHeightNotAllowed,
    VideoFrameRateNotAllowed,
    AudioStreamMissing,
    AudioCodecNotAllowed,
    AudioSampleRateNotAllowed,
    AudioChannelCountNotAllowed,
    MetadataUnavailable,
}

impl FindingCode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FileFormatNotAllowed => "FILE_FORMAT_NOT_ALLOWED",
            Self::FileDurationTooShort => "FILE_DURATION_TOO_SHORT",
            Self::FileDurationTooLong => "FILE_DURATION_TOO_LONG",
            Self::FileTooLarge => "FILE_TOO_LARGE",
            Self::VideoStreamMissing => "VIDEO_STREAM_MISSING",
            Self::VideoCodecNotAllowed => "VIDEO_CODEC_NOT_ALLOWED",
            Self::VideoWidthNotAllowed => "VIDEO_WIDTH_NOT_ALLOWED",
            Self::VideoHeightNotAllowed => "VIDEO_HEIGHT_NOT_ALLOWED",
            Self::VideoFrameRateNotAllowed => "VIDEO_FRAME_RATE_NOT_ALLOWED",
            Self::AudioStreamMissing => "AUDIO_STREAM_MISSING",
            Self::AudioCodecNotAllowed => "AUDIO_CODEC_NOT_ALLOWED",
            Self::AudioSampleRateNotAllowed => "AUDIO_SAMPLE_RATE_NOT_ALLOWED",
            Self::AudioChannelCountNotAllowed => "AUDIO_CHANNEL_COUNT_NOT_ALLOWED",
            Self::MetadataUnavailable => "METADATA_UNAVAILABLE",
        }
    }
}

impl fmt::Display for FindingCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Profile metadata echoed in validation reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportProfile {
    pub name: String,
    pub schema_version: u32,
}

/// Summary counters for a validation run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReportSummary {
    pub checks_evaluated: usize,
    pub checks_passed: usize,
    pub checks_failed: usize,
}

/// A single actionable validation failure.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub code: FindingCode,
    pub severity: Severity,
    pub target: String,
    pub field: String,
    pub expected: serde_json::Value,
    pub actual: serde_json::Value,
    pub message: String,
    pub remediation: String,
}

/// Shared report model rendered as terminal text, JSON, or Markdown.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidationReport {
    pub schema_version: u32,
    pub outspec_version: String,
    pub input: String,
    pub profile: ReportProfile,
    pub result: ValidationResult,
    pub summary: ReportSummary,
    pub findings: Vec<Finding>,
}
