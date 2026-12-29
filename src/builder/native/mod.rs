mod runtime;
mod entry;

use std::path::Path;
use std::process::Command;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::values::FunctionValue;
use inkwell::targets::{InitializationConfig, Target, TargetMachine, FileType, RelocMode, CodeModel};
use inkwell::OptimizationLevel;
use inkwell::AddressSpace;
use crate::builder::compiler::RuntimeFunctionCompiler;
use crate::builder::paper::Paper;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeOutputFormat {

    Executable,

    Object,

    Assembly,

    Bitcode,

    LlvmIr,
}

#[derive(Debug, Clone)]
pub struct NativeBuildConfig {
    pub opt_level: OptimizationLevel,
    pub reloc_mode: RelocMode,
    pub code_model: CodeModel,
    pub target_triple: Option<String>,
    pub cpu: Option<String>,
    pub features: Option<String>,
    pub emit_main: bool,
    pub linker: Option<String>,
    pub linker_args: Vec<String>,

    pub pure_aot: bool,
}

impl Default for NativeBuildConfig {
    fn default() -> Self {
        Self {
            opt_level: OptimizationLevel::Default,
            reloc_mode: RelocMode::PIC,
            code_model: CodeModel::Default,
            target_triple: None,
            cpu: None,
            features: None,
            emit_main: true,
            linker: None,
            linker_args: Vec::new(),
            pure_aot: false,
        }
    }
}

pub struct NativeCompiler<'ctx> {
    pub context: &'ctx Context,
    pub rfc: RuntimeFunctionCompiler<'ctx>,
}

impl<'ctx> NativeCompiler<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str) -> Self {
        let module = context.create_module(module_name);
        let rfc = RuntimeFunctionCompiler::new(context, module);
        Self {
            context,
            rfc,
        }
    }

    pub fn from_rfc(rfc: RuntimeFunctionCompiler<'ctx>) -> Self {
        let context = rfc.context;
        Self {
            context,
            rfc,
        }
    }

    pub fn module(&self) -> &Module<'ctx> {
        &self.rfc.module
    }

    pub fn compile_paper(&mut self, paper: &Paper) -> Result<FunctionValue<'ctx>, String> {
        self.rfc.compile_paper_function(paper)
            .ok_or_else(|| format!("Failed to compile Paper '{}' to native LLVM IR", paper.name))
    }

    pub fn predeclare_papers_pure(&mut self, papers: &[Paper]) {
        for paper in papers {
            if let Some(sz) = paper.return_struct_size {
                self.rfc.return_struct_sizes.insert(paper.name.clone(), sz);
            }
        }
        for paper in papers {
            self.rfc.predeclare_paper_pure(paper);
        }
    }

    pub fn compile_paper_pure(&mut self, paper: &Paper) -> Result<FunctionValue<'ctx>, String> {
        self.rfc.compile_paper_function_pure(paper)
            .ok_or_else(|| format!("Failed to compile Paper '{}' to pure native LLVM IR", paper.name))
    }

    pub fn create_target_machine(&self, config: &NativeBuildConfig) -> Result<TargetMachine, String> {
        Target::initialize_all(&InitializationConfig::default());
        let triple = if let Some(ref t) = config.target_triple {
            inkwell::targets::TargetTriple::create(t)
        } else {
            TargetMachine::get_default_triple()
        };

        let target = Target::from_triple(&triple).map_err(|e| e.to_string())?;

        let cpu = if let Some(ref c) = config.cpu {
            c.clone()
        } else {
            let host_cpu = TargetMachine::get_host_cpu_name().to_string_lossy().to_string();
            if host_cpu.is_empty() || host_cpu == "generic" {
                "native".to_string()
            } else {
                host_cpu
            }
        };

        let mut features = if let Some(ref f) = config.features {
            f.clone()
        } else {
            TargetMachine::get_host_cpu_features().to_string_lossy().to_string()
        };

        #[cfg(target_arch = "x86_64")]
        if config.features.is_none() {
            let mut extra_features = Vec::new();
            if is_x86_feature_detected!("avx2") && !features.contains("avx2") {
                extra_features.push("+avx2");
            }
            if is_x86_feature_detected!("fma") && !features.contains("fma") {
                extra_features.push("+fma");
            }
            if is_x86_feature_detected!("bmi1") && !features.contains("bmi") {
                extra_features.push("+bmi");
            }
            if is_x86_feature_detected!("bmi2") && !features.contains("bmi2") {
                extra_features.push("+bmi2");
            }
            if is_x86_feature_detected!("avx512f") && !features.contains("avx512f") {
                extra_features.push("+avx512f");
            }
            if !extra_features.is_empty() {
                if !features.is_empty() && !features.ends_with(',') {
                    features.push(',');
                }
                features.push_str(&extra_features.join(","));
            }
        }

        target.create_target_machine(
            &triple,
            &cpu,
            &features,
            config.opt_level,
            config.reloc_mode,
            config.code_model,
        ).ok_or_else(|| "Failed to create LLVM TargetMachine".to_string())
    }

    pub fn emit_object_file(&self, output_path: &Path, config: &NativeBuildConfig) -> Result<(), String> {
        if let Err(err) = self.rfc.module.verify() {
            eprintln!("LLVM module verification failed:\n{}", err.to_string());
            return Err(format!("LLVM module verification failed: {}", err.to_string()));
        }
        let tm = self.create_target_machine(config)?;
        if config.pure_aot {
            let options = inkwell::passes::PassBuilderOptions::create();
            options.set_loop_vectorization(true);
            options.set_loop_slp_vectorization(true);
            options.set_loop_unrolling(true);
            options.set_merge_functions(true);
            options.set_verify_each(false);
            let _ = self.rfc.module.run_passes("default<O3>", &tm, options);
        }
        tm.write_to_file(&self.rfc.module, FileType::Object, output_path)
            .map_err(|e| format!("Failed to write object file: {:?}", e))
    }

    pub fn emit_assembly(&self, output_path: &Path, config: &NativeBuildConfig) -> Result<(), String> {
        let tm = self.create_target_machine(config)?;
        if config.pure_aot {
            let options = inkwell::passes::PassBuilderOptions::create();
            options.set_loop_vectorization(true);
            options.set_loop_slp_vectorization(true);
            options.set_loop_unrolling(true);
            options.set_merge_functions(true);
            options.set_verify_each(false);
            let _ = self.rfc.module.run_passes("default<O3>", &tm, options);
        }
        tm.write_to_file(&self.rfc.module, FileType::Assembly, output_path)
            .map_err(|e| format!("Failed to write assembly file: {:?}", e))
    }

    pub fn emit_bitcode(&self, output_path: &Path) -> Result<(), String> {
        if self.rfc.module.write_bitcode_to_path(output_path) {
            Ok(())
        } else {
            Err("Failed to write bitcode to path".to_string())
        }
    }

    pub fn emit_llvm_ir(&self, output_path: &Path) -> Result<(), String> {
        self.rfc.module.print_to_file(output_path)
            .map_err(|e| format!("Failed to write LLVM IR: {:?}", e))
    }

    pub fn build_executable(&self, output_path: &Path, config: &NativeBuildConfig) -> Result<(), String> {
        let std_c_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/iris_std/iris_std.c");
        let use_clang_lto = (config.pure_aot || config.opt_level == OptimizationLevel::Aggressive)
            && config.linker.is_none()
            && std_c_path.exists()
            && Command::new("clang").arg("--version").output().map(|o| o.status.success()).unwrap_or(false);

        if use_clang_lto {
            if let Err(err) = self.rfc.module.verify() {
                eprintln!("LLVM module verification failed:\n{}", err.to_string());
                return Err(format!("LLVM module verification failed: {}", err.to_string()));
            }
            let bc_path = output_path.with_extension("tmp.bc");
            self.emit_bitcode(&bc_path)?;

            let mut cmd = Command::new("clang");
            cmd.arg(&bc_path);
            cmd.arg(&std_c_path);
            cmd.arg("-o");
            cmd.arg(output_path);
            cmd.arg("-O3");
            cmd.arg("-flto");
            cmd.arg("-march=native");
            cmd.arg("-ffast-math");
            cmd.arg("-Wno-override-module");
            if cfg!(target_os = "linux") {
                cmd.arg("-Wl,--as-needed");
            }
            cmd.arg("-lm");
            cmd.arg("-ldl");
            for arg in &config.linker_args {
                cmd.arg(arg);
            }

            let status = cmd.status().map_err(|e| {
                let _ = std::fs::remove_file(&bc_path);
                format!("Failed to invoke clang: {}", e)
            })?;
            let _ = std::fs::remove_file(&bc_path);
            if !status.success() {
                return Err(format!("clang LTO failed with status: {:?}", status.code()));
            }
            return Ok(());
        }

        let obj_path = output_path.with_extension("tmp.o");
        self.emit_object_file(&obj_path, config)?;

        let linker_cmd = config.linker.as_deref().unwrap_or("cc");
        let mut cmd = Command::new(linker_cmd);
        cmd.arg(&obj_path);
        cmd.arg("-o");
        cmd.arg(output_path);

        if config.pure_aot || config.opt_level == OptimizationLevel::Aggressive {
            cmd.arg("-O3");
            cmd.arg("-flto");
            cmd.arg("-march=native");
        }

        let std_lib_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/iris_std/libiris_std.a");
        if std_lib_path.exists() {
            cmd.arg(&std_lib_path);
            if cfg!(target_os = "linux") {
                cmd.arg("-Wl,--as-needed");
            }
            cmd.arg("-lm");
            cmd.arg("-ldl");
        }

        for arg in &config.linker_args {
            cmd.arg(arg);
        }

        let status = cmd.status().map_err(|e| {
            let _ = std::fs::remove_file(&obj_path);
            format!("Failed to invoke linker '{}': {}", linker_cmd, e)
        })?;

        let _ = std::fs::remove_file(&obj_path);

        if !status.success() {
            return Err(format!("Linker '{}' failed with status: {:?}", linker_cmd, status.code()));
        }

        Ok(())
    }

    pub fn build(&self, output_path: &Path, format: NativeOutputFormat, config: &NativeBuildConfig) -> Result<(), String> {
        match format {
            NativeOutputFormat::Executable => self.build_executable(output_path, config),
            NativeOutputFormat::Object => self.emit_object_file(output_path, config),
            NativeOutputFormat::Assembly => self.emit_assembly(output_path, config),
            NativeOutputFormat::Bitcode => self.emit_bitcode(output_path),
            NativeOutputFormat::LlvmIr => self.emit_llvm_ir(output_path),
        }
    }
}
