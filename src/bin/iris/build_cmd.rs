use crate::cli::{BuildCmd, EmitFormat, OptLevel};
use crate::lang::find_custom_lang;
use crate::style;
use iris::builder::native::{NativeBuildConfig, NativeCompiler, NativeOutputFormat};
use iris::builder::paper::Paper;
use std::path::{Path, PathBuf};

pub(crate) fn determine_output_path(input: &Path, output: Option<PathBuf>, format: EmitFormat) -> PathBuf {
    if let Some(path) = output {
        return path;
    }

    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    match format {
        EmitFormat::Exe => PathBuf::from(stem.into_owned()),
        EmitFormat::Obj => PathBuf::from(format!("{stem}.o")),
        EmitFormat::Asm => PathBuf::from(format!("{stem}.s")),
        EmitFormat::Bc => PathBuf::from(format!("{stem}.bc")),
        EmitFormat::Ll => PathBuf::from(format!("{stem}.ll")),
    }
}

pub(crate) fn execute_build(cmd: BuildCmd, extra_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(compiler_cmd) = find_custom_lang(&cmd.input) {
        let output_path = determine_output_path(&cmd.input, cmd.output.clone(), cmd.emit);
        let opt_str = match cmd.opt {
            OptLevel::None => "0",
            OptLevel::Less => "1",
            OptLevel::Default => "2",
            OptLevel::Aggressive => "3",
        };
        let status = std::process::Command::new(&compiler_cmd)
            .args(["--build", "-O", opt_str, "-o"])
            .arg(&output_path)
            .args(extra_args)
            .arg(&cmd.input)
            .status()?;
        if !status.success() {
            return Err(format!("Custom language compiler '{}' failed with status {:?}", compiler_cmd, status.code()).into());
        }
        return Ok(());
    }

    let output_path = determine_output_path(&cmd.input, cmd.output, cmd.emit);
    let paper = Paper::load_binary(&cmd.input)
        .map_err(|e| format!("Failed to load Paper file from {:?}: {}", cmd.input, e))?;

    let context = inkwell::context::Context::create();
    let mut compiler = NativeCompiler::new(&context, &paper.name);

    let native_format: NativeOutputFormat = cmd.emit.into();
    if cmd.pure {
        compiler.compile_paper_pure(&paper)?;
        if native_format == NativeOutputFormat::Executable || native_format == NativeOutputFormat::Object {
            compiler.emit_main_pure(&paper.name)?;
        }
    } else {
        compiler.compile_paper(&paper)?;
        compiler.emit_native_runtime()?;
        if native_format == NativeOutputFormat::Executable || native_format == NativeOutputFormat::Object {
            compiler.emit_main(&paper.name)?;
        }
    }

    let mut config = NativeBuildConfig::default();
    config.opt_level = cmd.opt.into();
    config.target_triple = cmd.target_triple;
    config.cpu = cmd.cpu;
    config.features = cmd.features;
    config.linker = cmd.linker;
    config.pure_aot = cmd.pure;

    if let Some(reloc) = cmd.reloc {
        config.reloc_mode = reloc.into();
    }
    if let Some(cm) = cmd.code_model {
        config.code_model = cm.into();
    }

    if !cmd.quiet {
        println!(
            "{} {:?} ({} {}, {} {:?}) -> {}",
            style::bold_cyan("Building"),
            cmd.input,
            style::dim("format:"),
            style::yellow(cmd.emit),
            style::dim("opt:"),
            style::yellow(format!("{:?}", cmd.opt)),
            style::bold_green(output_path.display())
        );
    }

    compiler.build(&output_path, native_format, &config)?;

    if !cmd.quiet {
        println!(
            "{} {}",
            style::bold_green("Successfully built:"),
            style::bold(output_path.display())
        );
    }

    Ok(())
}
