use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: graphics-lab reference --output <fresh-dir> --source-revision <40-hex>\nThe output parent must exist. This runs synthetic CPU correctness checks only.";

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let command = args.next().ok_or_else(|| USAGE.to_owned())?;
    if command == "--help" && args.next().is_none() {
        println!("{USAGE}");
        return Ok(());
    }
    if command != "reference" {
        return Err(USAGE.into());
    }
    let mut output = None;
    let mut revision = None;
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("missing value for {}", flag.to_string_lossy()))?;
        if flag == OsStr::new("--output") && output.is_none() {
            output = Some(PathBuf::from(value));
        } else if flag == OsStr::new("--source-revision") && revision.is_none() {
            revision = Some(
                value
                    .into_string()
                    .map_err(|_| "revision must be ASCII".to_owned())?,
            );
        } else {
            return Err(format!(
                "unknown or repeated option: {}",
                flag.to_string_lossy()
            ));
        }
    }
    let output = output.ok_or("--output is required")?;
    let revision = revision.ok_or("--source-revision is required")?;
    let result = graphics_lab::run_reference(&output, &revision)?;
    println!("CPU correctness passed: {} pixels compared, {} damage pixels, {} negative-control mismatches. Artifacts: {}",
        result.compared_pixels, result.damage_pixels, result.negative_control_mismatches, output.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
