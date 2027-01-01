use crate::error::ReportError;
use crate::model::{Finding, ValidationReport, ValidationResult};
use serde_json::Value;
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

/// Supported report output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    Terminal,
    Json,
    Markdown,
}

/// Renders a shared `ValidationReport` in the requested format.
pub fn render_report(
    report: &ValidationReport,
    format: ReportFormat,
) -> Result<String, ReportError> {
    match format {
        ReportFormat::Terminal => Ok(render_terminal(report)),
        ReportFormat::Json => render_json(report),
        ReportFormat::Markdown => Ok(render_markdown(report)),
    }
}

/// Renders a concise, ANSI-free terminal report.
#[must_use]
pub fn render_terminal(report: &ValidationReport) -> String {
    let mut out = String::new();
    let verdict = match report.result {
        ValidationResult::Pass => "PASS",
        ValidationResult::Fail => "FAIL",
    };

    let _ = writeln!(out, "OutSpec {} — {}", report.outspec_version, verdict);
    let _ = writeln!(out, "Input:   {}", report.input);
    let _ = writeln!(
        out,
        "Profile: {} (schema v{})",
        report.profile.name, report.profile.schema_version
    );
    let _ = writeln!(
        out,
        "Checks:  {} evaluated, {} passed, {} failed",
        report.summary.checks_evaluated, report.summary.checks_passed, report.summary.checks_failed
    );

    if report.findings.is_empty() {
        let _ = writeln!(out, "\nAll configured delivery requirements passed.");
        return out;
    }

    for finding in &report.findings {
        let _ = writeln!(out);
        let _ = writeln!(out, "FAIL {}", finding.code);
        let _ = writeln!(out, "  Field:    {}", finding.field);
        let _ = writeln!(out, "  Expected: {}", format_value(&finding.expected));
        let _ = writeln!(out, "  Actual:   {}", format_value(&finding.actual));
        let _ = writeln!(out, "  Reason:   {}", finding.message);
        let _ = writeln!(out, "  Fix:      {}", finding.remediation);
    }

    out
}

/// Renders the stable versioned JSON report contract with no extraneous output.
pub fn render_json(report: &ValidationReport) -> Result<String, ReportError> {
    let mut rendered =
        serde_json::to_string_pretty(report).map_err(|err| ReportError::Serialize {
            message: err.to_string(),
        })?;
    rendered.push('\n');
    Ok(rendered)
}

/// Renders a readable Markdown report suitable for pull requests or delivery handoffs.
#[must_use]
pub fn render_markdown(report: &ValidationReport) -> String {
    let mut out = String::new();
    let verdict = match report.result {
        ValidationResult::Pass => "PASS",
        ValidationResult::Fail => "FAIL",
    };

    let _ = writeln!(out, "# OutSpec Validation Report ({verdict})");
    let _ = writeln!(out);
    let _ = writeln!(out, "- **OutSpec Version:** `{}`", report.outspec_version);
    let _ = writeln!(out, "- **Input:** {}", markdown_code_span(&report.input));
    let _ = writeln!(
        out,
        "- **Profile:** {} (`schema_version = {}`)",
        markdown_profile_name(&report.profile.name),
        report.profile.schema_version
    );
    let _ = writeln!(out, "- **Result:** `{}`", report.result);
    let _ = writeln!(
        out,
        "- **Summary:** {} evaluated, {} passed, {} failed",
        report.summary.checks_evaluated, report.summary.checks_passed, report.summary.checks_failed
    );

    if report.findings.is_empty() {
        let _ = writeln!(out);
        let _ = writeln!(out, "All configured delivery requirements passed.");
        return out;
    }

    let _ = writeln!(out);
    let _ = writeln!(out, "## Findings");

    for finding in &report.findings {
        write_markdown_finding(&mut out, finding);
    }

    out
}

/// Safely writes a rendered report to disk without overwriting existing files,
/// the input media file, or the profile file.
pub fn write_report_to_file(
    output_path: &Path,
    input_path: &Path,
    profile_path: &Path,
    content: &str,
) -> Result<(), ReportError> {
    if paths_refer_to_same_file(output_path, input_path) {
        return Err(ReportError::OutputCollidesWithInput {
            path: output_path.to_path_buf(),
        });
    }
    if paths_refer_to_same_file(output_path, profile_path) {
        return Err(ReportError::OutputCollidesWithProfile {
            path: output_path.to_path_buf(),
        });
    }

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output_path)
        .map_err(|source| {
            if source.kind() == std::io::ErrorKind::AlreadyExists {
                ReportError::OutputExists {
                    path: output_path.to_path_buf(),
                }
            } else {
                ReportError::WriteFailed {
                    path: Some(output_path.to_path_buf()),
                    source,
                }
            }
        })?;

    file.write_all(content.as_bytes())
        .and_then(|()| file.flush())
        .map_err(|source| ReportError::WriteFailed {
            path: Some(output_path.to_path_buf()),
            source,
        })
}

fn markdown_code_span(value: &str) -> String {
    let longest = value.split(|ch| ch != '`').map(str::len).max().unwrap_or(0);
    if longest == 0 {
        format!("`{value}`")
    } else {
        let fence = "`".repeat(longest + 1);
        format!("{fence} {value} {fence}")
    }
}

fn markdown_profile_name(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(
            ch,
            '\\' | '*' | '_' | '`' | '[' | ']' | '~' | '<' | '>' | '&'
        ) {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

fn write_markdown_finding(out: &mut String, finding: &Finding) {
    let _ = writeln!(out);
    let _ = writeln!(out, "### `{}` (`{}`)", finding.code, finding.field);
    let _ = writeln!(out);
    let _ = writeln!(out, "- **Target:** `{}`", finding.target);
    let _ = writeln!(out, "- **Expected:** `{}`", format_value(&finding.expected));
    let _ = writeln!(out, "- **Actual:** `{}`", format_value(&finding.actual));
    let _ = writeln!(out, "- **Explanation:** {}", finding.message);
    let _ = writeln!(out, "- **Remediation:** {}", finding.remediation);
}

fn format_value(value: &Value) -> String {
    match value {
        Value::Null => "unavailable".to_string(),
        Value::String(s) => s.clone(),
        Value::Array(items) => {
            let formatted = items
                .iter()
                .map(|item| match item {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{formatted}]")
        }
        other => other.to_string(),
    }
}

fn paths_refer_to_same_file(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}
