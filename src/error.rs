use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// Stable process exit codes defined by the OutSpec v0.1 contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ExitCode {
    /// Media was inspected and all configured delivery requirements passed.
    Pass = 0,
    /// Media was inspected, but one or more profile requirements failed.
    DeliveryFailed = 1,
    /// Invalid CLI arguments, unreadable/invalid profile, or unsupported profile schema.
    UsageOrProfile = 2,
    /// Input media unavailable/unreadable, FFprobe failure/timeout, or invalid FFprobe JSON.
    Inspection = 3,
    /// Report serialization or output-file write failure.
    Output = 4,
}

impl ExitCode {
    #[must_use]
    pub const fn as_i32(self) -> i32 {
        self as i32
    }
}

/// Errors raised while loading or validating a TOML delivery profile.
#[derive(Debug)]
pub enum ProfileError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: Option<PathBuf>,
        message: String,
    },
    UnsupportedSchemaVersion {
        found: Option<i64>,
        supported: u32,
    },
    Validation {
        field: String,
        message: String,
    },
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "failed to read profile '{}': {source}", path.display())
            }
            Self::Parse {
                path: Some(path),
                message,
            } => write!(f, "failed to parse profile '{}': {message}", path.display()),
            Self::Parse {
                path: None,
                message,
            } => write!(f, "failed to parse profile TOML: {message}"),
            Self::UnsupportedSchemaVersion {
                found: Some(found),
                supported,
            } => write!(
                f,
                "unsupported profile schema_version {found}; OutSpec v0.1 supports only schema_version = {supported}"
            ),
            Self::UnsupportedSchemaVersion {
                found: None,
                supported,
            } => write!(
                f,
                "missing required profile field 'schema_version'; OutSpec v0.1 requires schema_version = {supported}"
            ),
            Self::Validation { field, message } => {
                write!(f, "invalid profile field '{field}': {message}")
            }
        }
    }
}

impl std::error::Error for ProfileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Errors raised while inspecting local media via filesystem metadata or FFprobe.
#[derive(Debug)]
pub enum ProbeError {
    InputNotFound {
        path: PathBuf,
    },
    InputNotFile {
        path: PathBuf,
    },
    InputMetadata {
        path: PathBuf,
        source: std::io::Error,
    },
    FfprobeNotFound {
        executable: PathBuf,
    },
    SpawnFailed {
        executable: PathBuf,
        source: std::io::Error,
    },
    Timeout {
        timeout: Duration,
    },
    NonZeroExit {
        code: Option<i32>,
        stderr_excerpt: String,
    },
    OutputTooLarge {
        limit_bytes: usize,
    },
    InvalidUtf8 {
        source: std::string::FromUtf8Error,
    },
    InvalidJson {
        message: String,
    },
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputNotFound { path } => {
                write!(f, "input media file not found: '{}'", path.display())
            }
            Self::InputNotFile { path } => {
                write!(
                    f,
                    "input path is not a regular file: '{}'",
                    path.display()
                )
            }
            Self::InputMetadata { path, source } => {
                write!(
                    f,
                    "failed to read metadata for input '{}': {source}",
                    path.display()
                )
            }
            Self::FfprobeNotFound { executable } => write!(
                f,
                "FFprobe executable '{}' was not found on PATH; install FFmpeg/FFprobe and ensure 'ffprobe' is available on PATH",
                executable.display()
            ),
            Self::SpawnFailed { executable, source } => write!(
                f,
                "failed to launch FFprobe '{}': {source}",
                executable.display()
            ),
            Self::Timeout { timeout } => write!(
                f,
                "FFprobe inspection timed out after {} seconds and the process was terminated",
                timeout.as_secs()
            ),
            Self::NonZeroExit {
                code,
                stderr_excerpt,
            } => {
                let status = match code {
                    Some(c) => format!("exit code {c}"),
                    None => "termination by signal".to_string(),
                };
                if stderr_excerpt.is_empty() {
                    write!(f, "FFprobe failed with {status}")
                } else {
                    write!(f, "FFprobe failed with {status}: {stderr_excerpt}")
                }
            }
            Self::OutputTooLarge { limit_bytes } => write!(
                f,
                "FFprobe metadata output exceeded the {limit_bytes}-byte safety limit"
            ),
            Self::InvalidUtf8 { source } => {
                write!(f, "FFprobe output was not valid UTF-8: {source}")
            }
            Self::InvalidJson { message } => {
                write!(f, "FFprobe returned invalid or unexpected JSON: {message}")
            }
        }
    }
}

impl std::error::Error for ProbeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InputMetadata { source, .. } | Self::SpawnFailed { source, .. } => Some(source),
            Self::InvalidUtf8 { source } => Some(source),
            _ => None,
        }
    }
}

/// Errors raised while serializing or writing a validation report.
#[derive(Debug)]
pub enum ReportError {
    Serialize {
        message: String,
    },
    OutputExists {
        path: PathBuf,
    },
    OutputCollidesWithInput {
        path: PathBuf,
    },
    OutputCollidesWithProfile {
        path: PathBuf,
    },
    WriteFailed {
        path: Option<PathBuf>,
        source: std::io::Error,
    },
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Serialize { message } => write!(f, "failed to serialize report: {message}"),
            Self::OutputExists { path } => write!(
                f,
                "refusing to overwrite existing output file '{}'; choose a new output path",
                path.display()
            ),
            Self::OutputCollidesWithInput { path } => write!(
                f,
                "refusing to write report to '{}': output path matches the input media file",
                path.display()
            ),
            Self::OutputCollidesWithProfile { path } => write!(
                f,
                "refusing to write report to '{}': output path matches the delivery profile",
                path.display()
            ),
            Self::WriteFailed {
                path: Some(path),
                source,
            } => write!(f, "failed to write report to '{}': {source}", path.display()),
            Self::WriteFailed { path: None, source } => {
                write!(f, "failed to write report to stdout: {source}")
            }
        }
    }
}

impl std::error::Error for ReportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::WriteFailed { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Top-level application error mapped to stable exit codes.
#[derive(Debug)]
pub enum AppError {
    Profile(ProfileError),
    Probe(ProbeError),
    Report(ReportError),
}

impl AppError {
    #[must_use]
    pub const fn exit_code(&self) -> ExitCode {
        match self {
            Self::Profile(_) => ExitCode::UsageOrProfile,
            Self::Probe(_) => ExitCode::Inspection,
            Self::Report(_) => ExitCode::Output,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Profile(err) => write!(f, "{err}"),
            Self::Probe(err) => write!(f, "{err}"),
            Self::Report(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Profile(err) => Some(err),
            Self::Probe(err) => Some(err),
            Self::Report(err) => Some(err),
        }
    }
}

impl From<ProfileError> for AppError {
    fn from(value: ProfileError) -> Self {
        Self::Profile(value)
    }
}

impl From<ProbeError> for AppError {
    fn from(value: ProbeError) -> Self {
        Self::Probe(value)
    }
}

impl From<ReportError> for AppError {
    fn from(value: ReportError) -> Self {
        Self::Report(value)
    }
}
