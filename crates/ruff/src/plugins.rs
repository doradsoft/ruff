//! Explicitly selected checker executables for `ruffp check`.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use anyhow::{Context, Result, anyhow, ensure};
use ruff_db::diagnostic::{Annotation, Diagnostic, DiagnosticId, SecondaryCode, Severity, Span};
use ruff_linter::registry::Rule;
use ruff_python_ast::PySourceType;
use ruff_source_file::SourceFileBuilder;
use ruff_text_size::TextRange;
use ruffp_plugin::{Check, Finding, Request};

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(crate) struct PluginError(String);

/// Resolves the executable once so no PATH lookup depends on a file being checked.
pub(crate) fn executable(value: &str) -> Result<PathBuf> {
    let path = Path::new(value).canonicalize()?;
    ensure!(path.is_file(), "expected a checker executable");
    Ok(path)
}

pub(crate) fn check(
    plugins: &[PathBuf],
    path: &Path,
    source: &str,
    source_type: PySourceType,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<()> {
    if plugins.is_empty() {
        return Ok(());
    }

    let name = path.to_string_lossy();
    let request = serde_json::to_vec(&Request::Check(Check {
        path: name.to_string(),
        source: source.to_owned(),
        source_type,
    }))?;
    let mut file = None;
    for plugin in plugins {
        // Keep pipe errors local. The CLI treats a broken stdout pipe as a successful exit.
        let findings = invoke(plugin, &request, source).map_err(|err| {
            PluginError(format!(
                "Plugin {} failed on {name}: {err:#}",
                plugin.display()
            ))
        })?;
        for finding in findings {
            let file =
                file.get_or_insert_with(|| SourceFileBuilder::new(name.as_ref(), source).finish());
            let range = TextRange::new(finding.start.into(), finding.end.into());
            let mut diagnostic = Diagnostic::new(
                DiagnosticId::lint("plugin"),
                Severity::Error,
                finding.message,
            );
            diagnostic.set_secondary_code(SecondaryCode::new(finding.code));
            diagnostic.annotate(Annotation::primary(
                Span::from(file.clone()).with_range(range),
            ));
            diagnostics.push(diagnostic);
        }
    }
    Ok(())
}

fn invoke(plugin: &Path, request: &[u8], source: &str) -> Result<Vec<Finding>> {
    let mut child = Command::new(plugin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().context("missing plugin stdin")?;
    // Drain stdout while writing to avoid deadlock when both pipes fill.
    let output = thread::scope(|scope| -> Result<_> {
        let writer = scope.spawn(move || stdin.write_all(request));
        let output = child.wait_with_output()?;
        ensure!(output.status.success(), "{}", output.status);
        writer
            .join()
            .map_err(|_| anyhow!("plugin writer panicked"))??;
        Ok(output)
    })?;
    let findings: Vec<Finding> =
        serde_json::from_slice(&output.stdout).context("invalid check/v1 response")?;
    for finding in &findings {
        let code = &finding.code;
        let prefix = code.trim_end_matches(|c: char| c.is_ascii_digit());
        ensure!(
            !prefix.is_empty()
                && prefix.len() < code.len()
                && prefix.bytes().all(|b| b.is_ascii_uppercase())
                && Rule::from_code(code).is_err(),
            "invalid or built-in rule code {code:?}"
        );
        ensure!(
            !finding.message.trim().is_empty(),
            "empty message for {code}"
        );
        ensure!(
            source
                .get(finding.start as usize..finding.end as usize)
                .is_some(),
            "invalid UTF-8 byte range {}..{} for {code}",
            finding.start,
            finding.end
        );
    }
    Ok(findings)
}
