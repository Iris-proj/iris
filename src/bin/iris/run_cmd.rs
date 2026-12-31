use crate::cli::{OptLevel, RunCmd, TargetKind};
use crate::lang::find_custom_lang;
use crate::manifest::IrisManifest;
use crate::style;
use iris::builder::paper::Paper;
use iris::data::bytecode::load_function;
use iris::vm::engine::IrisEngine;

pub(crate) fn execute_run(cmd: RunCmd, extra_args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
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
    let opt = if cmd.opt == OptLevel::Default {
        manifest_pair
            .and_then(|(_, m)| m.build.opt_level.as_deref())
            .and_then(|s| s.parse::<OptLevel>().ok())
            .unwrap_or(cmd.opt)
    } else {
        cmd.opt
    };
    let target_opt = cmd.target.or_else(|| {
        manifest_pair
            .and_then(|(_, m)| m.build.target.as_deref())
            .and_then(|s| s.parse::<TargetKind>().ok())
    });

    if let Some(compiler_cmd) = find_custom_lang(&input) {
        let opt_str = match opt {
            OptLevel::None => "0",
            OptLevel::Less => "1",
            OptLevel::Default => "2",
            OptLevel::Aggressive => "3",
        };
        let mut proc = std::process::Command::new(&compiler_cmd);
        proc.args(["--run", "-O", opt_str]);
        if let Some(target) = target_opt {
            proc.args(["--target", &target.to_string()]);
        }
        if manifest_pair.and_then(|(_, m)| m.debug.warn_perf) == Some(true) {
            proc.arg("--warn-perf");
        }
        if cmd.quiet {
            proc.arg("-q");
        }
        proc.args(extra_args).arg(&input);
        let status = proc.status()?;
        if !status.success() {
            return Err(format!("Custom language runner '{}' failed with status {:?}", compiler_cmd, status.code()).into());
        }
        return Ok(());
    }

    if input.extension().and_then(|s| s.to_str()) == Some("ic") {
        let func = load_function(
            input
                .to_str()
                .ok_or("Invalid non-UTF8 input path string")?,
        )?;
        let mut engine = IrisEngine::new();
        engine.push_frame(std::rc::Rc::new(func), 0)?;
        engine.run()?;
        if let Some(val) = engine.stack.pop() {
            println!("{} {val:?}", style::bold_green("Result:"));
        }
        return Ok(());
    }

    let paper = Paper::load_binary(&input)
        .map_err(|e| format!("Failed to load Paper file from {:?}: {}", input, e))?;

    let opt_level = opt.into();

    let target = target_opt.unwrap_or(TargetKind::Native);
    match target {
        TargetKind::Native => {
            let code = paper.run_native_inherit(opt_level)?;
            if !cmd.quiet || code != 0 {
                if code == 0 {
                    println!(
                        "{} {}",
                        style::dim("Process exited with code:"),
                        style::green(code)
                    );
                } else {
                    eprintln!(
                        "{} {}",
                        style::bold_red("Process exited with code:"),
                        style::bold_red(code)
                    );
                }
            }
        }
        TargetKind::Vm => {
            let mut engine = IrisEngine::new();
            let res = paper.run_vm(&mut engine)?;
            println!("{} {res:?}", style::bold_cyan("VM Result:"));
        }
        TargetKind::Cpu => {
            let context = inkwell::context::Context::create();
            let module = context.create_module(&paper.name);
            let rfc = iris::builder::compiler::RuntimeFunctionCompiler::new(&context, module);
            let ee = rfc
                .module
                .create_jit_execution_engine(opt_level)
                .map_err(|e| format!("JIT Engine error: {e:?}"))?;
            rfc.setup_ee(&ee);
            let res = paper.run_cpu(&rfc, &ee)?;
            println!("{} {res:?}", style::bold_magenta("CPU JIT Result:"));
        }
        TargetKind::Gpu => {
            let mut gpu = iris::vm::gpu::GpuDevice::new();
            let res = paper.run_gpu(&mut gpu)?;
            println!("{} {:?}", style::bold_yellow("GPU Result:"), res.return_value);
        }
    }

    Ok(())
}
