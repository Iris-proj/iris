use crate::cli::CheckCmd;
use crate::lang::find_custom_lang;
use crate::style;
use iris::builder::paper::Paper;
use iris::data::bytecode::load_function;

pub(crate) fn execute_check(cmd: CheckCmd, extra_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(compiler_cmd) = find_custom_lang(&cmd.input) {
        let mut proc = std::process::Command::new(&compiler_cmd);
        proc.arg("--check").args(extra_args).arg(&cmd.input);
        let status = proc.status()?;
        if !status.success() {
            return Err(format!("Custom language checker '{}' failed with status {:?}", compiler_cmd, status.code()).into());
        }
        return Ok(());
    }

    if cmd.input.extension().and_then(|s| s.to_str()) == Some("ic") {
        load_function(
            cmd.input
                .to_str()
                .ok_or("Invalid non-UTF8 input path string")?,
        )?;
        println!("{} {}", style::bold_green("ok"), cmd.input.display());
        return Ok(());
    }

    Paper::load_binary(&cmd.input)
        .map_err(|e| format!("Failed to load Paper file from {:?}: {}", cmd.input, e))?;
    println!("{} {}", style::bold_green("ok"), cmd.input.display());
    Ok(())
}
