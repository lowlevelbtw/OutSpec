use crate::error::{AppError, ExitCode, ReportError};
use crate::model::ValidationResult;
use crate::probe::{DEFAULT_FFPROBE_TIMEOUT, probe_file_with_config};
use crate::profile::Profile;
use crate::report::{ReportFormat, render_report, write_report_to_file};
use crate::validate::validate;
use clap::{Parser, Subcommand, ValueEnum};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Parser)]
#[command(
    name = "outspec",
    version,
    about = "Media delivery, checked. Validate local audio/video files against TOML delivery profiles."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Validate a local media file against a TOML delivery profile.
    Check {
        /// Path to the local audio/video file to inspect.
        input: PathBuf,
        /// Path to the TOML delivery profile.
        #[arg(long)]
        profile: PathBuf,
        /// Output report format.
        #[arg(long, value_enum, default_value_t = CliFormat::Terminal)]
        format: CliFormat,
        /// Optional output file path (refuses to overwrite existing files).
        #[arg(long)]
        output: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CliFormat {
    Terminal,
    Json,
    Markdown,
}

impl From<CliFormat> for ReportFormat {
    fn from(value: CliFormat) -> Self {
        match value {
            CliFormat::Terminal => Self::Terminal,
            CliFormat::Json => Self::Json,
            CliFormat::Markdown => Self::Markdown,
        }
    }
}

/// Runs the OutSpec CLI using `ffprobe` on `PATH` and the default timeout.
pub fn run<I, T, WOut, WErr>(args: I, stdout: &mut WOut, stderr: &mut WErr) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
    WOut: Write,
    WErr: Write,
{
    run_with_ffprobe(
        args,
        Path::new("ffprobe"),
        DEFAULT_FFPROBE_TIMEOUT,
        stdout,
        stderr,
    )
}

/// Runs the OutSpec CLI with an explicit FFprobe executable path and timeout.
/// Exposed for deterministic CLI testing without mutating process `PATH`.
pub fn run_with_ffprobe<I, T, WOut, WErr>(
    args: I,
    ffprobe_bin: &Path,
    timeout: Duration,
    stdout: &mut WOut,
    stderr: &mut WErr,
) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
    WOut: Write,
    WErr: Write,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(parsed) => parsed,
        Err(err) => {
            if err.use_stderr() {
                let _ = write!(stderr, "{err}");
                return ExitCode::UsageOrProfile;
            }
            let _ = write!(stdout, "{err}");
            return ExitCode::Pass;
        }
    };

    match execute(cli, ffprobe_bin, timeout, stdout) {
        Ok(code) => code,
        Err(err) => {
            let _ = writeln!(stderr, "error: {err}");
            err.exit_code()
        }
    }
}

fn execute<WOut: Write>(
    cli: Cli,
    ffprobe_bin: &Path,
    timeout: Duration,
    stdout: &mut WOut,
) -> Result<ExitCode, AppError> {
    match cli.command {
        Commands::Check {
            input,
            profile: profile_path,
            format,
            output,
        } => {
            let profile = Profile::from_file(&profile_path)?;
            let media = probe_file_with_config(ffprobe_bin, &input, timeout)?;
            let input_display = input.to_string_lossy();
            let report = validate(&input_display, &profile, &media);
            let rendered = render_report(&report, format.into())?;

            if let Some(output_path) = output {
                write_report_to_file(&output_path, &input, &profile_path, &rendered)?;
            } else {
                stdout
                    .write_all(rendered.as_bytes())
                    .and_then(|()| stdout.flush())
                    .map_err(|source| ReportError::WriteFailed { path: None, source })?;
            }

            let code = match report.result {
                ValidationResult::Pass => ExitCode::Pass,
                ValidationResult::Fail => ExitCode::DeliveryFailed,
            };
            Ok(code)
        }
    }
}
