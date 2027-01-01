mod cli;
mod error;
mod trim;
mod wav;
use clap::{CommandFactory, Parser};
use error::Failure;
use serde_json::json;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};
pub const VERSION: &str = "1.0.1.0";
fn default_output(p: &Path) -> PathBuf {
    let mut name = p.file_stem().unwrap_or_default().to_os_string();
    name.push("_trimmed.wav");
    p.with_file_name(name)
}
fn occupied(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok()
}
fn show(p: &Path, e: &Failure) {
    eprintln!(
        "ERROR [{}]: {}\n  File: {}\n  Cause: {}\n  Solution: {}",
        e.code,
        e.message,
        p.display(),
        e.cause,
        e.solution
    );
}
pub fn run(threshold_mode: bool) -> ExitCode {
    let a = cli::Args::parse();
    let invalid = if threshold_mode && a.threshold.is_none() {
        Some("Specify -t -80 (threshold in dBFS).")
    } else if !threshold_mode && a.threshold.is_some() {
        Some("Use mm-threshold-trim for threshold removal.")
    } else if a.inputs.len() > 1 && a.output.is_some() {
        Some("Remove -o for multiple inputs or process one file at a time.")
    } else {
        None
    };
    if let Some(msg) = invalid {
        cli::Args::command()
            .error(clap::error::ErrorKind::ArgumentConflict, msg)
            .print()
            .ok();
        return ExitCode::from(2);
    }
    let outputs: Vec<_> = a
        .inputs
        .iter()
        .map(|p| {
            if a.analyze_only {
                None
            } else {
                Some(a.output.clone().unwrap_or_else(|| default_output(p)))
            }
        })
        .collect();
    if let Some(r) = a.report.as_ref().filter(|p| p.as_os_str() != "-")
        && (occupied(r)
            || a.inputs.iter().any(|p| p == r)
            || outputs.iter().flatten().any(|p| p == r))
    {
        show(
            r,
            &Failure::new(
                "PATH_CONFLICT",
                "Report path unavailable",
                "Path exists or conflicts with audio",
                "Choose a separate unused report path.",
            ),
        );
        return ExitCode::from(1);
    }
    let mut results = Vec::new();
    let mut failed = false;
    for (input, output) in a.inputs.iter().zip(outputs.iter()) {
        eprintln!("INFO: Processing {}", input.display());
        let result = if let Some(p) = output
            .as_ref()
            .filter(|p| occupied(p) || a.inputs.contains(p))
        {
            Err(Failure::new(
                "OUTPUT_EXISTS",
                "Output path unavailable",
                format!("{} exists or is an input path", p.display()),
                "Choose an unused output path with -o or process separately.",
            ))
        } else {
            trim::process(input, output.as_deref(), &a)
        };
        match result {
            Ok(v) => results.push(v),
            Err(e) => {
                failed = true;
                show(input, &e);
                results.push(json!({"input":input,"status":"error","error":e}));
            }
        }
    }
    if let Some(r) = &a.report {
        let value = if results.len() == 1 {
            results[0].clone()
        } else {
            json!(results)
        };
        let save = || -> error::Result<()> {
            let bytes = serde_json::to_vec_pretty(&value).map_err(|e| {
                Failure::new(
                    "REPORT_FAILED",
                    "JSON serialization failed",
                    e.to_string(),
                    "Check report data and retry.",
                )
            })?;
            if r.as_os_str() == "-" {
                let mut out = std::io::stdout().lock();
                out.write_all(&bytes)
                    .and_then(|_| out.write_all(b"\n"))
                    .and_then(|_| out.flush())
                    .map_err(|e| Failure::io(e, true))?;
            } else {
                let parent = r
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                let mut t =
                    tempfile::NamedTempFile::new_in(parent).map_err(|e| Failure::io(e, true))?;
                t.write_all(&bytes)
                    .and_then(|_| t.as_file().sync_all())
                    .map_err(|e| Failure::io(e, true))?;
                t.persist_noclobber(r)
                    .map_err(|e| Failure::io(e.error, true))?;
            }
            Ok(())
        };
        if let Err(e) = save() {
            show(r, &e);
            eprintln!("INFO: Successfully created audio outputs are retained.");
            failed = true;
        }
    }
    let successes = results.iter().filter(|v| v["status"] == "success").count();
    eprintln!(
        "INFO: {} succeeded, {} failed.",
        successes,
        results.len() - successes
    );
    ExitCode::from(if failed { 1 } else { 0 })
}
