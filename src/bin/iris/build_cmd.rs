use crate::cli::{BuildCmd, EmitFormat, OptLevel};
use crate::lang::find_custom_lang;
use crate::manifest::IrisManifest;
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
    let output_override = cmd
        .output
        .clone()
        .or_else(|| manifest_pair.and_then(|(mpath, m)| m.resolve_output(mpath)));
    let opt = if cmd.opt == OptLevel::Default {
        manifest_pair
            .and_then(|(_, m)| m.build.opt_level.as_deref())
            .and_then(|s| s.parse::<OptLevel>().ok())
            .unwrap_or(cmd.opt)
    } else {
        cmd.opt
    };

    if let Some(compiler_cmd) = find_custom_lang(&input) {
        let output_path = determine_output_path(&input, output_override, cmd.emit);
        let opt_str = match opt {
            OptLevel::None => "0",
            OptLevel::Less => "1",
            OptLevel::Default => "2",
            OptLevel::Aggressive => "3",
        };
        let mut proc = std::process::Command::new(&compiler_cmd);
        proc.args(["--build", "-O", opt_str, "-o"]).arg(&output_path);
        if manifest_pair.and_then(|(_, m)| m.debug.warn_perf) == Some(true) {
            proc.arg("--warn-perf");
        }
        let status = proc.args(extra_args).arg(&input).status()?;
        if !status.success() {
            return Err(format!("Custom language compiler '{}' failed with status {:?}", compiler_cmd, status.code()).into());
        }
        return Ok(());
    }

    let output_path = determine_output_path(&input, output_override, cmd.emit);
    let paper = Paper::load_binary(&input)
        .map_err(|e| format!("Failed to load Paper file from {:?}: {}", input, e))?;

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
    config.opt_level = opt.into();
    config.target_triple = cmd.target_triple;
    config.cpu = cmd.cpu;
    config.features = cmd.features;
    config.linker = cmd
        .linker
        .or_else(|| manifest_pair.and_then(|(_, m)| m.build.linker.clone()));
    config.pure_aot = cmd.pure || manifest_pair.and_then(|(_, m)| m.build.pure).unwrap_or(false);
    if let Some((_, m)) = manifest_pair {
        config.linker_args.extend(m.build.linker_args.iter().cloned());
    }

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
