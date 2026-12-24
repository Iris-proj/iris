mod std_decls;
mod codegen;
mod codegen_pure;
mod ivm;
mod runtime;

pub use runtime::*;

use inkwell::context::Context;
use inkwell::execution_engine::{ExecutionEngine, JitFunction};
use inkwell::module::Module;
use inkwell::types::{FloatType, FunctionType, IntType, PointerType, VoidType};
use inkwell::{AddressSpace, FloatPredicate, IntPredicate};
use inkwell::values::{BasicValue, FloatValue, FunctionValue, IntValue};
use crate::builder::paper::Paper;
use crate::builder::part::{BinaryOperationType, DecimalCalculateType, DecimalComparisonType, IntegerCalculateType, IntegerComparisonType, Part, Size, UnaryMathType};
use crate::vm::chunk::{Chunk, ChunkWriter};
use crate::vm::engine::IrisEngine;
use crate::vm::opcode::OpCode;
use crate::vm::value::Value;

pub type Func = unsafe extern "C" fn(iris_engine: *mut IrisEngine);

#[allow(unused)]
pub struct RuntimeFunctionCompiler<'ctx> {
    pub context: &'ctx Context,
    pub module: Module<'ctx>,

    vm_type: PointerType<'ctx>,
    function_type: FunctionType<'ctx>,
    null_type: VoidType<'ctx>,
    bool_type: IntType<'ctx>,
    i8_type: IntType<'ctx>,
    i16_type: IntType<'ctx>,
    i32_type: IntType<'ctx>,
    i64_type: IntType<'ctx>,
    i128_type: IntType<'ctx>,
    f32_type: FloatType<'ctx>,
    f64_type: FloatType<'ctx>,

    print_fn: FunctionValue<'ctx>,
    push_bool_fn: FunctionValue<'ctx>,
    push_i32_fn: FunctionValue<'ctx>,
    push_i64_fn: FunctionValue<'ctx>,
    push_f32_fn: FunctionValue<'ctx>,
    push_f64_fn: FunctionValue<'ctx>,
    get_global_id_fn: FunctionValue<'ctx>,
    get_thread_idx_fn: FunctionValue<'ctx>,
    get_block_idx_fn: FunctionValue<'ctx>,
    spawn_detached_fn: FunctionValue<'ctx>,
    push_str_fn: FunctionValue<'ctx>,
}

struct DualStack<'ctx> {
    ints: Vec<IntValue<'ctx>>,
    floats: Vec<FloatValue<'ctx>>,
    order: Vec<bool>,
}
impl<'ctx> DualStack<'ctx> {
    fn new() -> Self {
        Self { ints: Vec::new(), floats: Vec::new(), order: Vec::new() }
    }
    fn push_int(&mut self, v: IntValue<'ctx>) {
        self.ints.push(v);
        self.order.push(false);
    }
    fn push_float(&mut self, v: FloatValue<'ctx>) {
        self.floats.push(v);
        self.order.push(true);
    }
    fn pop_int(&mut self) -> Option<IntValue<'ctx>> {
        if let Some(pos) = self.order.iter().rposition(|&f| !f) {
            self.order.remove(pos);
        }
        self.ints.pop()
    }
    fn pop_float(&mut self) -> Option<FloatValue<'ctx>> {
        if let Some(pos) = self.order.iter().rposition(|&f| f) {
            self.order.remove(pos);
        }
        self.floats.pop()
    }
    fn pop_is_float(&mut self) -> Option<bool> {
        self.order.pop()
    }
    fn clear(&mut self) {
        self.ints.clear();
        self.floats.clear();
        self.order.clear();
    }
}

impl<'ctx> RuntimeFunctionCompiler<'ctx> {
    pub fn new(context: &'ctx Context, module: Module<'ctx>) -> Self {
        let i8_type = context.i8_type();
        let i64_type = context.i64_type();
        let null_type = context.void_type();
        let vm_type = context.ptr_type(AddressSpace::from(0));
        let function_type =  i8_type.fn_type(&[vm_type.into()], false);
        let print_fn = module.get_function("iris_print_logic")
            .unwrap_or_else(|| module.add_function("iris_print_logic", function_type, None));
        let push_bool_type = null_type.fn_type(&[vm_type.into(), context.bool_type().into()], false);
        let push_bool_fn = module.get_function("iris_push_bool")
            .unwrap_or_else(|| module.add_function("iris_push_bool", push_bool_type, None));
        let push_i32_type = null_type.fn_type(&[vm_type.into(), context.i32_type().into()], false);
        let push_i32_fn = module.get_function("iris_push_i32")
            .unwrap_or_else(|| module.add_function("iris_push_i32", push_i32_type, None));
        let push_i64_type = null_type.fn_type(&[vm_type.into(), i64_type.into()], false);
        let push_i64_fn = module.get_function("iris_push_i64")
            .unwrap_or_else(|| module.add_function("iris_push_i64", push_i64_type, None));
        let push_f32_type = null_type.fn_type(&[vm_type.into(), context.f32_type().into()], false);
        let push_f32_fn = module.get_function("iris_push_f32")
            .unwrap_or_else(|| module.add_function("iris_push_f32", push_f32_type, None));
        let push_f64_type = null_type.fn_type(&[vm_type.into(), context.f64_type().into()], false);
        let push_f64_fn = module.get_function("iris_push_f64")
            .unwrap_or_else(|| module.add_function("iris_push_f64", push_f64_type, None));

        let get_id_type = i64_type.fn_type(&[vm_type.into()], false);
        let get_global_id_fn = module.get_function("iris_get_global_id")
            .unwrap_or_else(|| module.add_function("iris_get_global_id", get_id_type, None));
        let get_thread_idx_fn = module.get_function("iris_get_thread_idx")
            .unwrap_or_else(|| module.add_function("iris_get_thread_idx", get_id_type, None));
        let get_block_idx_fn = module.get_function("iris_get_block_idx")
            .unwrap_or_else(|| module.add_function("iris_get_block_idx", get_id_type, None));

        let spawn_type = null_type.fn_type(&[
            context.ptr_type(AddressSpace::from(0)).into(),
            i64_type.into(),
        ], false);
        let spawn_detached_fn = module.get_function("iris_spawn_detached")
            .unwrap_or_else(|| module.add_function("iris_spawn_detached", spawn_type, None));

        let push_str_type = null_type.fn_type(&[
            vm_type.into(),
            context.ptr_type(AddressSpace::from(0)).into(),
            i64_type.into(),
        ], false);
        let push_str_fn = module.get_function("iris_push_str")
            .unwrap_or_else(|| module.add_function("iris_push_str", push_str_type, None));

        RuntimeFunctionCompiler {
            context,
            module,
            vm_type,
            function_type,
            null_type,
            bool_type: context.bool_type(),
            i8_type,
            i16_type: context.i16_type(),
            i32_type: context.i32_type(),
            i64_type,
            i128_type: context.i128_type(),
            f32_type: context.f32_type(),
            f64_type: context.f64_type(),

            print_fn,
            push_bool_fn,
            push_i32_fn,
            push_i64_fn,
            push_f32_fn,
            push_f64_fn,
            get_global_id_fn,
            get_thread_idx_fn,
            get_block_idx_fn,
            spawn_detached_fn,
            push_str_fn,
        }
    }

    pub fn setup_ee(&self, ee: &ExecutionEngine){
        ee.add_global_mapping(&self.print_fn, iris_print_logic as *const () as usize);
        ee.add_global_mapping(&self.push_bool_fn, iris_push_bool_logic as *const () as usize);
        ee.add_global_mapping(&self.push_i32_fn, iris_push_i32_logic as *const () as usize);
        ee.add_global_mapping(&self.push_i64_fn, iris_push_i64_logic as *const () as usize);
        ee.add_global_mapping(&self.push_f32_fn, iris_push_f32_logic as *const () as usize);
        ee.add_global_mapping(&self.push_f64_fn, iris_push_f64_logic as *const () as usize);
        ee.add_global_mapping(&self.get_global_id_fn, iris_get_global_id as *const () as usize);
        ee.add_global_mapping(&self.get_thread_idx_fn, iris_get_thread_idx as *const () as usize);
        ee.add_global_mapping(&self.get_block_idx_fn, iris_get_block_idx as *const () as usize);
        ee.add_global_mapping(&self.spawn_detached_fn, iris_spawn_detached as *const () as usize);
        ee.add_global_mapping(&self.push_str_fn, iris_push_str as *const () as usize);

        for (sym_name, addr) in crate::iris_std::get_iris_std_symbols() {
            if let Some(func) = self.get_or_declare_std_function(sym_name) {
                ee.add_global_mapping(&func, addr);
            }
        }
    }

    pub fn optimize_pure_function(&self, _function: FunctionValue<'ctx>) {
        inkwell::targets::Target::initialize_all(&inkwell::targets::InitializationConfig::default());
        let triple = inkwell::targets::TargetMachine::get_default_triple();
        if let Ok(target) = inkwell::targets::Target::from_triple(&triple) {
            let host_cpu = inkwell::targets::TargetMachine::get_host_cpu_name().to_string_lossy().to_string();
            let cpu = if host_cpu.is_empty() || host_cpu == "generic" {
                "native".to_string()
            } else {
                host_cpu
            };
            let mut features = inkwell::targets::TargetMachine::get_host_cpu_features().to_string_lossy().to_string();
            #[cfg(target_arch = "x86_64")]
            {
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
            if let Some(tm) = target.create_target_machine(
                &triple,
                &cpu,
                &features,
                inkwell::OptimizationLevel::Aggressive,
                inkwell::targets::RelocMode::PIC,
                inkwell::targets::CodeModel::Default,
            ) {
                let options = inkwell::passes::PassBuilderOptions::create();
                options.set_loop_vectorization(true);
                options.set_loop_slp_vectorization(true);
                options.set_loop_unrolling(true);
                options.set_verify_each(false);
                let _ = self.module.run_passes("default<O3>", &tm, options);
            }
        }
    }

    pub fn jit_compile<'a>(
        &self,
        paper: Paper,
        ee: &'a ExecutionEngine<'ctx>
    ) -> Option<JitFunction<'a, Func>> {
        let _ = self.compile_paper_function(&paper)?;
        unsafe {
            ee.get_function::<Func>(paper.name.as_str()).ok()
        }
    }
}
