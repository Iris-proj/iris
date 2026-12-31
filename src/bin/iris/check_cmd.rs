use crate::cli::CheckCmd;
use crate::lang::find_custom_lang;
use crate::manifest::IrisManifest;
use crate::style;
use iris::builder::paper::Paper;
use iris::data::bytecode::load_function;

pub(crate) fn execute_check(cmd: CheckCmd, extra_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let cwd = std::env::current_dir()?;
    let discovered = match &cmd.input {
        Some(p) => IrisManifest::discover(p)?,
        None => IrisManifest::discover(&cwd)?,
    };
    let manifest_pair = discovered.as_ref();
    let input = match cmd.input.clone() {
        Some(p) => p,
        None => {
            let (mpath, manifest) = manifest_pair
                .ok_or("no input file provided and no iris.toml found")?;
            manifest
                .resolve_entry(mpath)
                .ok_or("iris.toml is missing [package].entry")?
        }
    };

    if let Some(compiler_cmd) = find_custom_lang(&input) {
        let mut proc = std::process::Command::new(&compiler_cmd);
        proc.arg("--check");
        if manifest_pair.and_then(|(_, m)| m.debug.warn_perf) == Some(true) {
            proc.arg("--warn-perf");
        }
        proc.args(extra_args).arg(&input);
        let status = proc.status()?;
        if !status.success() {
            return Err(format!("Custom language checker '{}' failed with status {:?}", compiler_cmd, status.code()).into());
        }
        return Ok(());
    }

    if input.extension().and_then(|s| s.to_str()) == Some("ic") {
        load_function(
            input
                .to_str()
                .ok_or("Invalid non-UTF8 input path string")?,
        )?;
        println!("{} {}", style::bold_green("ok"), input.display());
        return Ok(());
    }

    Paper::load_binary(&input)
        .map_err(|e| format!("Failed to load Paper file from {:?}: {}", input, e))?;
    println!("{} {}", style::bold_green("ok"), input.display());
    Ok(())
}
