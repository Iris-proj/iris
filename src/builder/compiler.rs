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

    pub fn get_or_declare_std_function(&self, name: &str) -> Option<FunctionValue<'ctx>> {
        let sym_name = if name.starts_with("__iris_std_") {
            name.to_string()
        } else {
            format!("__iris_std_{}", name)
        };

        if let Some(f) = self.module.get_function(&sym_name) {
            return Some(f);
        }

        let ptr_type = self.context.ptr_type(AddressSpace::from(0));
        let void_type = self.null_type;
        let f64_type = self.f64_type;
        let i64_type = self.i64_type;
        let i32_type = self.i32_type;
        let i8_type = self.i8_type;

        let fn_type = match sym_name.as_str() {
            "__iris_std_math_abs" | "__iris_std_math_sqrt" | "__iris_std_math_sin"
            | "__iris_std_math_cos" | "__iris_std_math_floor" | "__iris_std_math_ceil" => {
                f64_type.fn_type(&[f64_type.into()], false)
            }
            "__iris_std_math_abs_i64" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_math_pow" | "__iris_std_math_min" | "__iris_std_math_max" => {
                f64_type.fn_type(&[f64_type.into(), f64_type.into()], false)
            }
            "__iris_std_math_min_i64" | "__iris_std_math_max_i64"
            | "__iris_std_arith_add" | "__iris_std_arith_sub" | "__iris_std_arith_mul"
            | "__iris_std_arith_div" | "__iris_std_arith_idiv" | "__iris_std_arith_mod"
            | "__iris_std_val_eq" | "__iris_std_val_lt" | "__iris_std_val_le" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_math_fma" => {
                f64_type.fn_type(&[f64_type.into(), f64_type.into(), f64_type.into()], false)
            }
            "__iris_std_mem_copy" | "__iris_std_debug_call_check" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_mem_set" => {
                void_type.fn_type(&[i64_type.into(), i8_type.into(), i64_type.into()], false)
            }
            "__iris_std_mem_compare" => {
                i32_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_stack_alloc" => {
                i64_type.fn_type(&[i8_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_stack_top" => {
                i64_type.fn_type(&[i8_type.into()], false)
            }
            "__iris_std_stack_set_top" => {
                void_type.fn_type(&[i8_type.into(), i64_type.into()], false)
            }
            "__iris_std_stack_reset" => {
                void_type.fn_type(&[i8_type.into()], false)
            }
            "__iris_std_vec_alloc" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_vec_push" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_vec_pop" | "__iris_std_vec_len" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_vec_get" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_vec_set" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_alloc" => {
                i64_type.fn_type(&[ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_concat" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_concat_n" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_sub" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_byte_at" => {
                i8_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_cmp" => {
                i32_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_len" | "__iris_std_val_len" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_str_bytes" => {
                ptr_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_str_from_int" | "__iris_std_str_from_any" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_str_from_dec" => {
                i64_type.fn_type(&[f64_type.into()], false)
            }
            "__iris_std_io_println_iris_str" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_map_alloc" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_map_set" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_map_get" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_map_has" => {
                i32_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_io_print_str" | "__iris_std_io_print_iris_str" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_io_println_int" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_io_println_dec" => {
                void_type.fn_type(&[f64_type.into()], false)
            }
            "__iris_std_math_tointeger" | "__iris_std_math_type" | "__iris_std_io_type"
            | "__iris_std_io_input" | "__iris_std_io_output" | "__iris_std_io_lines_file"
            | "__iris_std_str_packsize" | "__iris_std_str_dump" | "__iris_std_utf8_char" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_utf8_codepoint" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_unpack" | "__iris_std_utf8_len" | "__iris_std_utf8_offset" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_pack" => {
                i64_type.fn_type(
                    &[
                        i64_type.into(),
                        i64_type.into(),
                        i64_type.into(),
                        i64_type.into(),
                        i64_type.into(),
                    ],
                    false,
                )
            }
            "__iris_std_math_ult" | "__iris_std_os_setlocale" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_io_flush" => {
                i64_type.fn_type(&[], false)
            }
            "__iris_std_io_close" | "__iris_std_os_execute" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_math_tan" | "__iris_std_math_asin" | "__iris_std_math_acos"
            | "__iris_std_math_exp" | "__iris_std_math_deg" | "__iris_std_math_rad"
            | "__iris_std_math_modf_int" | "__iris_std_math_modf_frac" => {
                f64_type.fn_type(&[f64_type.into()], false)
            }
            "__iris_std_table_move" => {
                i64_type.fn_type(
                    &[
                        i64_type.into(),
                        i64_type.into(),
                        i64_type.into(),
                        i64_type.into(),
                        i64_type.into(),
                    ],
                    false,
                )
            }
            "__iris_std_table_set_n" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_math_atan" | "__iris_std_math_log" | "__iris_std_math_fmod" => {
                f64_type.fn_type(&[f64_type.into(), f64_type.into()], false)
            }
            "__iris_std_math_randomseed" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_math_random" => {
                f64_type.fn_type(&[], false)
            }
            "__iris_std_math_random_i64" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_os_difftime" => {
                f64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_io_read_fmt" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_io_read_line" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_fs_file_open" => {
                i32_type.fn_type(&[i64_type.into(), i32_type.into()], false)
            }
            "__iris_std_fs_file_read" | "__iris_std_fs_file_write" => {
                i64_type.fn_type(&[i32_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_fs_file_close" => {
                i32_type.fn_type(&[i32_type.into()], false)
            }
            "__iris_std_sys_clock_nanos" | "__iris_std_sys_args_count" => {
                i64_type.fn_type(&[], false)
            }
            "__iris_std_os_clock" => {
                f64_type.fn_type(&[], false)
            }
            "__iris_std_os_time" | "__iris_std_os_tmpname" => {
                i64_type.fn_type(&[], false)
            }
            "__iris_std_os_remove" | "__iris_std_io_file_close" | "__iris_std_io_file_read_line" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_os_rename" | "__iris_std_io_open" | "__iris_std_io_file_write" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_io_file_flush" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_sys_args_get" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_sys_exit" => {
                void_type.fn_type(&[i32_type.into()], false)
            }
            "__iris_std_table_alloc" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_set_metatable" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_get_metatable" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_table_set" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_get" | "__iris_std_table_get_any" | "__iris_std_table_ensure_arr" | "__iris_std_table_ensure_arr_w" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_set_any" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_set_arr_len" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_concat" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_unpack" => {
                i64_type.fn_type(&[i64_type.into(), ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_sort" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_table_has" => {
                i32_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_raw_get" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_raw_set" => {
                void_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_dispatch_mmbin" => {
                i64_type.fn_type(&[i32_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_table_inext" | "__iris_std_table_next" => {
                i32_type.fn_type(&[i64_type.into(), ptr_type.into(), ptr_type.into()], false)
            }
            "__iris_std_vararg_pack" => {
                i64_type.fn_type(&[ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_vararg_unpack" => {
                i64_type.fn_type(&[i64_type.into(), ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_match" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_match_multi" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into(), ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_char" => {
                i64_type.fn_type(&[ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_gsub" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into(), i64_type.into(), ptr_type.into()], false)
            }
            "__iris_std_str_gmatch_next" => {
                i64_type.fn_type(&[i64_type.into(), ptr_type.into(), i64_type.into()], false)
            }
            "__iris_std_os_getenv" | "__iris_std_lua_load" | "__iris_std_lua_load_exec" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_os_date" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_format" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into(), i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_upper" | "__iris_std_str_lower" | "__iris_std_sys_type" | "__iris_std_str_to_number" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_sys_assert" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_find" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_rep" => {
                i64_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_str_reverse" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            _ => return None,
        };

        Some(self.module.add_function(&sym_name, fn_type, None))
    }

    pub fn compile_paper_function(
        &self,
        paper: &Paper,
    ) -> Option<FunctionValue<'ctx>> {
        let mut val_stack = DualStack::new();
        let mut vector_values: Vec<inkwell::values::VectorValue<'ctx>> = vec![];
        let mut locals_map: std::collections::HashMap<String, inkwell::values::PointerValue<'ctx>> = std::collections::HashMap::new();

        let function = if let Some(existing) = self.module.get_function(paper.name.as_str()) {
            if existing.count_basic_blocks() > 0 {
                return Some(existing);
            }
            existing
        } else {
            self.module.add_function(paper.name.as_str(), self.function_type, None)
        };
        let basic_block = self.context.append_basic_block(function, "entry");

        let entry_builder = self.context.create_builder();
        entry_builder.position_at_end(basic_block);
        for part in &paper.parts {
            match part {
                Part::PushLocal(name) | Part::StoreLocal(name) => {
                    if name != "global_id" && name != "thread_idx" && name != "block_idx" {
                        locals_map.entry(name.clone()).or_insert_with(|| {
                            entry_builder.build_alloca(self.i64_type, name).unwrap()
                        });
                    }
                }
                _ => {}
            }
        }
        let mut label_blocks: std::collections::HashMap<String, inkwell::basic_block::BasicBlock<'ctx>> = std::collections::HashMap::new();
        for part in &paper.parts {
            if let Part::Label(name) = part {
                if !label_blocks.contains_key(name) {
                    let bb = self.context.append_basic_block(function, name.as_str());
                    label_blocks.insert(name.clone(), bb);
                }
            }
        }

        let builder = self.context.create_builder();
        builder.position_at_end(basic_block);
        let ptr_type = self.context.ptr_type(AddressSpace::from(0));
        let mut local_is_float: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut local_is_bool: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut try_targets: Vec<String> = Vec::new();

        let engine_ptr = function.get_first_param()?.into_pointer_value();

        for part in paper.parts.clone() {
            match part {
                Part::Print => {
                    if let Some(fval) = val_stack.pop_float() {
                        let fval_f64 = if fval.get_type() == self.f64_type {
                            fval
                        } else {
                            builder.build_float_ext(fval, self.f64_type, "ext_f64").unwrap()
                        };
                        let _ = builder.build_call(self.push_f64_fn, &[engine_ptr.into(), fval_f64.into()], "push_f64_call");
                    } else if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            let _ = builder.build_call(self.push_bool_fn, &[engine_ptr.into(), val.into()], "push_bool_call");
                        } else if val.get_type() == self.i64_type {
                            let _ = builder.build_call(self.push_i64_fn, &[engine_ptr.into(), val.into()], "push_i64_call");
                        } else {
                            let val_i32 = if val.get_type() == self.i32_type {
                                val
                            } else {
                                builder.build_int_truncate(val, self.i32_type, "trunc_i32").unwrap()
                            };
                            let _ = builder.build_call(self.push_i32_fn, &[engine_ptr.into(), val_i32.into()], "push_i32_call");
                        }
                    }
                    let _ = builder.build_call(self.print_fn, &[engine_ptr.into()], "print_call");
                },
                Part::String(s) => {
                    let str_val = builder.build_global_string_ptr(&s, "str_lit").unwrap();
                    let len_val = self.i64_type.const_int(s.len() as u64, false);
                    let _ = builder.build_call(self.push_str_fn, &[engine_ptr.into(), str_val.as_pointer_value().into(), len_val.into()], "push_str_call");
                },
                Part::Integer(size, value, unsigned) => {
                    match size {
                        Size::S8 => {
                            val_stack.push_int(self.i8_type.const_int(value, unsigned));
                        },
                        Size::S16 => {
                            val_stack.push_int(self.i16_type.const_int(value, unsigned));
                        },
                        Size::S32 => {
                            val_stack.push_int(self.i32_type.const_int(value, unsigned));
                        },
                        Size::S64 => {
                            val_stack.push_int(self.i64_type.const_int(value, unsigned));
                        },
                        Size::S128 => {
                            val_stack.push_int(self.i128_type.const_int(value, unsigned));
                        }
                    }
                },
                Part::CalculateInteger(_size, mode) => {
                    let rhs = if let Some(i) = val_stack.pop_int() {
                        i
                    } else if let Some(f) = val_stack.pop_float() {
                        builder.build_float_to_signed_int(f, self.i64_type, "f2i_rhs").unwrap()
                    } else {
                        self.i64_type.const_int(0, false)
                    };
                    let lhs = if let Some(i) = val_stack.pop_int() {
                        i
                    } else if let Some(f) = val_stack.pop_float() {
                        builder.build_float_to_signed_int(f, self.i64_type, "f2i_lhs").unwrap()
                    } else {
                        self.i64_type.const_int(0, false)
                    };
                    let lhs_bits = lhs.get_type().get_bit_width();
                    let rhs_bits = rhs.get_type().get_bit_width();
                    let (lhs, rhs) = if lhs_bits < rhs_bits {
                        (builder.build_int_s_extend(lhs, rhs.get_type(), "sext_l").unwrap(), rhs)
                    } else if rhs_bits < lhs_bits {
                        (lhs, builder.build_int_s_extend(rhs, lhs.get_type(), "sext_r").unwrap())
                    } else {
                        (lhs, rhs)
                    };
                    match mode {
                        IntegerCalculateType::Add => {
                            val_stack.push_int(builder.build_int_add(lhs, rhs, "add_tmp").unwrap())
                        },
                        IntegerCalculateType::Sub => {
                            val_stack.push_int(builder.build_int_sub(lhs, rhs, "sub_tmp").unwrap())
                        },
                        IntegerCalculateType::Mul => {
                            val_stack.push_int(builder.build_int_mul(lhs, rhs, "mul_tmp").unwrap())
                        },
                        IntegerCalculateType::Div(unsigned) => {
                            if unsigned {
                                val_stack.push_int(builder.build_int_unsigned_div(lhs, rhs, "div_tmp").unwrap())
                            }
                            else {
                                val_stack.push_int(builder.build_int_signed_div(lhs, rhs, "div_tmp").unwrap())
                            }
                        },
                        IntegerCalculateType::Rem(unsigned) => {
                            if unsigned {
                                val_stack.push_int(builder.build_int_unsigned_rem(lhs, rhs, "rem_tmp").unwrap())
                            }
                            else {
                                val_stack.push_int(builder.build_int_signed_rem(lhs, rhs, "rem_tmp").unwrap())
                            }
                        }
                    }
                },
                Part::ComparisonInteger(mode, unsigned, _size) => {
                    let rhs = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let lhs = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let lhs_bits = lhs.get_type().get_bit_width();
                    let rhs_bits = rhs.get_type().get_bit_width();
                    let (lhs, rhs) = if lhs_bits < rhs_bits {
                        let lhs_ext = if unsigned {
                            builder.build_int_z_extend(lhs, rhs.get_type(), "zext_l").unwrap()
                        } else {
                            builder.build_int_s_extend(lhs, rhs.get_type(), "sext_l").unwrap()
                        };
                        (lhs_ext, rhs)
                    } else if rhs_bits < lhs_bits {
                        let rhs_ext = if unsigned {
                            builder.build_int_z_extend(rhs, lhs.get_type(), "zext_r").unwrap()
                        } else {
                            builder.build_int_s_extend(rhs, lhs.get_type(), "sext_r").unwrap()
                        };
                        (lhs, rhs_ext)
                    } else {
                        (lhs, rhs)
                    };
                    match mode {
                        IntegerComparisonType::Equal => {
                            val_stack.push_int(builder.build_int_compare(IntPredicate::EQ, lhs, rhs, "eq_tmp").unwrap());
                        },
                        IntegerComparisonType::NotEqual => {
                            val_stack.push_int(builder.build_int_compare(IntPredicate::NE, lhs, rhs, "ne_tmp").unwrap());
                        },
                        IntegerComparisonType::Greater => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::UGT} else {IntPredicate::SGT}, lhs, rhs, "g_tmp").unwrap());
                        },
                        IntegerComparisonType::GreaterEqual => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::UGE} else {IntPredicate::SGE}, lhs, rhs, "ge_tmp").unwrap());
                        },
                        IntegerComparisonType::Less => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::ULT} else {IntPredicate::SLT}, lhs, rhs, "l_tmp").unwrap());
                        },
                        IntegerComparisonType::LessEqual => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::ULE} else {IntPredicate::SLE}, lhs, rhs, "le_tmp").unwrap());
                        }
                    }
                },
                Part::ResizeInteger(current_size, to_size, z_or_s) => {
                    let value = val_stack.pop_int().unwrap();

                    fn size_to_type<'a>(size: Size, rfc: &RuntimeFunctionCompiler<'a>) -> IntType<'a> {
                        match size {
                            Size::S8 => { rfc.i8_type},
                            Size::S16 => { rfc.i16_type},
                            Size::S32 => { rfc.i32_type},
                            Size::S64 => { rfc.i64_type},
                            Size::S128 => { rfc.i128_type},
                        }
                    }
                    let to_type = size_to_type(to_size, self);

                    if current_size < to_size {
                        if z_or_s {
                            val_stack.push_int(builder.build_int_z_extend(value, to_type, "tmp_rsz").unwrap())
                        }
                        else {
                            val_stack.push_int(builder.build_int_s_extend(value, to_type, "tmp_rsz").unwrap())
                        }
                    }
                    else if current_size > to_size {
                        val_stack.push_int(builder.build_int_truncate(value, to_type, "tmp_rsz").unwrap())
                    }
                    else {
                        val_stack.push_int(value);
                    }
                },
                Part::IntegerToDecimal(unsigned, mode) => {
                    let value = val_stack.pop_int().unwrap();

                    let float_type = match mode { Size::S32 => {self.f32_type}, Size::S64 => {self.f64_type}, _ => unreachable!()};

                    val_stack.push_float(
                        if unsigned {builder.build_unsigned_int_to_float(value, float_type, "tmp_i2f").unwrap()}
                        else {builder.build_signed_int_to_float(value, float_type, "tmp_i2f").unwrap()})
                }
                Part::ReturnInteger => {
                    if let Some(fval) = val_stack.pop_float() {
                        let ival = builder.build_float_to_signed_int(fval, self.i64_type, "f2i_ret").unwrap();
                        let _ = builder.build_call(self.push_i64_fn, &[engine_ptr.into(), ival.into()], "push_i64_call");
                    } else if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            let _ = builder.build_call(self.push_bool_fn, &[engine_ptr.into(), val.into()], "push_bool_call");
                        } else if val.get_type() == self.i64_type {
                            let _ = builder.build_call(self.push_i64_fn, &[engine_ptr.into(), val.into()], "push_i64_call");
                        } else {
                            let val_i32 = if val.get_type() == self.i32_type {
                                val
                            } else {
                                builder.build_int_truncate(val, self.i32_type, "trunc_i32").unwrap()
                            };
                            let _ = builder.build_call(self.push_i32_fn, &[engine_ptr.into(), val_i32.into()], "push_i32_call");
                        }
                    }
                    if let Some(current_bb) = builder.get_insert_block() {
                        if current_bb.get_terminator().is_none() {
                            builder.build_return(Some(&self.i8_type.const_int(0, false))).ok();
                            let dead_bb = self.context.append_basic_block(function, "after_ret_int");
                            builder.position_at_end(dead_bb);
                        }
                    }
                }
                Part::Decimal(size, value) => {
                    match size {
                        Size::S32 => {
                            val_stack.push_float(self.f32_type.const_float(value));
                        },
                        Size::S64 => {
                            val_stack.push_float(self.f64_type.const_float(value));
                        },
                        _ => {

                        }
                    }
                }
                Part::CalculateDecimal(_size, mode) => {
                    let rhs = if let Some(f) = val_stack.pop_float() {
                        f
                    } else if let Some(i) = val_stack.pop_int() {
                        builder.build_signed_int_to_float(i, self.f64_type, "i2f_rhs").unwrap()
                    } else {
                        self.f64_type.const_float(0.0)
                    };
                    let lhs = if let Some(f) = val_stack.pop_float() {
                        f
                    } else if let Some(i) = val_stack.pop_int() {
                        builder.build_signed_int_to_float(i, self.f64_type, "i2f_lhs").unwrap()
                    } else {
                        self.f64_type.const_float(0.0)
                    };

                    match mode {
                        DecimalCalculateType::Add => {
                            val_stack.push_float(builder.build_float_add(lhs, rhs, "add_tmp").unwrap());
                        },
                        DecimalCalculateType::Sub => {
                            val_stack.push_float(builder.build_float_sub(lhs, rhs, "sub_tmp").unwrap());
                        },
                        DecimalCalculateType::Mul => {
                            val_stack.push_float(builder.build_float_mul(lhs, rhs, "mul_tmp").unwrap());
                        },
                        DecimalCalculateType::Div => {
                            val_stack.push_float(builder.build_float_div(lhs, rhs, "div_tmp").unwrap());
                        },
                        DecimalCalculateType::Rem => {
                            val_stack.push_float(builder.build_float_rem(lhs, rhs, "rem_tmp").unwrap());
                        }
                    }
                },
                Part::DecimalNegative => {
                    let value = val_stack.pop_float().unwrap();
                    val_stack.push_float(builder.build_float_neg(value, "neg_tmp").unwrap());
                },
                Part::ComparisonDecimal(mode, ordered) => {
                    let rhs = val_stack.pop_float().unwrap();
                    let lhs = val_stack.pop_float().unwrap();

                    match mode {
                        DecimalComparisonType::Equal => {
                            val_stack.push_int(
                                builder.build_float_compare(
                                    if ordered { FloatPredicate::OEQ } else { FloatPredicate::UEQ },
                                    lhs,
                                    rhs,
                                    "eq_tmp",
                                ).unwrap()
                            );
                        }
                        DecimalComparisonType::NotEqual => {
                            val_stack.push_int(
                                builder.build_float_compare(
                                    if ordered { FloatPredicate::ONE } else { FloatPredicate::UNE },
                                    lhs,
                                    rhs,
                                    "ne_tmp",
                                ).unwrap()
                            );
                        }
                        DecimalComparisonType::Greater => {
                            val_stack.push_int(
                                builder.build_float_compare(
                                    if ordered { FloatPredicate::OGT } else { FloatPredicate::UGT },
                                    lhs,
                                    rhs,
                                    "gt_tmp",
                                ).unwrap()
                            );
                        }
                        DecimalComparisonType::GreaterEqual => {
                            val_stack.push_int(
                                builder.build_float_compare(
                                    if ordered { FloatPredicate::OGE } else { FloatPredicate::UGE },
                                    lhs,
                                    rhs,
                                    "ge_tmp",
                                ).unwrap()
                            );
                        }
                        DecimalComparisonType::Less => {
                            val_stack.push_int(
                                builder.build_float_compare(
                                    if ordered { FloatPredicate::OLT } else { FloatPredicate::ULT },
                                    lhs,
                                    rhs,
                                    "lt_tmp",
                                ).unwrap()
                            );
                        }
                        DecimalComparisonType::LessEqual => {
                            val_stack.push_int(
                                builder.build_float_compare(
                                    if ordered { FloatPredicate::OLE } else { FloatPredicate::ULE },
                                    lhs,
                                    rhs,
                                    "le_tmp",
                                ).unwrap()
                            );
                        }
                    }
                },
                Part::ResizeDecimal(extend) => {
                    let value = val_stack.pop_float().unwrap();

                    if extend {
                        val_stack.push_float(builder.build_float_ext(value, self.f64_type, "tmp_ext").unwrap());
                    }
                    else {
                        val_stack.push_float(builder.build_float_trunc(value, self.f32_type, "tmp_trc").unwrap());
                    }
                },
                Part::DecimalToInteger(unsigned, mode) => {
                    let value = val_stack.pop_float().unwrap();

                    let int_type =
                        match mode {
                            Size::S8 => {self.i8_type},
                            Size::S16 => {self.i16_type},
                            Size::S32 => {self.i32_type},
                            Size::S64 => {self.i64_type},
                            Size::S128 => {self.i128_type},
                        };

                    val_stack.push_int(
                        if unsigned {builder.build_float_to_unsigned_int(value, int_type, "tmp_i2f").unwrap()}
                        else {builder.build_float_to_signed_int(value, int_type, "tmp_i2f").unwrap()})
                }
                Part::BinaryOperation(mode) => {
                    let rhs = val_stack.pop_int().unwrap();
                    let lhs = val_stack.pop_int().unwrap();

                    match mode {
                        BinaryOperationType::LShift => {
                            val_stack.push_int(builder.build_left_shift(lhs, rhs, "ls").unwrap());
                        },
                        BinaryOperationType::RShift(sg) => {
                            val_stack.push_int(builder.build_right_shift(lhs, rhs, sg, "ls").unwrap());
                        },
                        BinaryOperationType::And => {
                            val_stack.push_int(builder.build_and(lhs, rhs, "and_tmp").unwrap());
                        },
                        BinaryOperationType::Or => {
                            val_stack.push_int(builder.build_or(lhs, rhs, "or_tmp").unwrap());
                        },
                        BinaryOperationType::Xor => {
                            val_stack.push_int(builder.build_xor(lhs, rhs, "xor_tmp").unwrap());
                        }
                    }
                },
                Part::Bool(value) => {
                    val_stack.push_int(self.bool_type.const_int(if value {1} else {0}, false));
                },
                Part::Pop => {
                    let _ = val_stack.pop_int();
                }
                Part::Dup => {
                    if let Some(top) = val_stack.ints.last().cloned() {
                        val_stack.push_int(top);
                    }
                }
                Part::Swap => {
                    let len = val_stack.ints.len();
                    if len >= 2 {
                        val_stack.ints.swap(len - 1, len - 2);
                    }
                }
                Part::RotateThree => {
                    let len = val_stack.ints.len();
                    if len >= 3 {
                        let c = val_stack.pop_int().unwrap();
                        let b = val_stack.pop_int().unwrap();
                        let a = val_stack.pop_int().unwrap();
                        val_stack.push_int(b);
                        val_stack.push_int(c);
                        val_stack.push_int(a);
                    }
                }
                Part::PushNull => {
                    val_stack.push_int(self.i64_type.const_int(0, false));
                }
                Part::Nop => {}
                Part::Label(name) => {
                    if let Some(target_bb) = label_blocks.get(&name) {
                        if let Some(current_bb) = builder.get_insert_block() {
                            if current_bb.get_terminator().is_none() {
                                builder.build_unconditional_branch(*target_bb).ok();
                            } else {
                                val_stack.clear();
                            }
                        }
                        builder.position_at_end(*target_bb);
                    }
                }
                Part::Jump(name) => {
                    if let Some(target_bb) = label_blocks.get(&name) {
                        builder.build_unconditional_branch(*target_bb).ok();
                        val_stack.clear();
                        let dead_bb = self.context.append_basic_block(function, "after_jump");
                        builder.position_at_end(dead_bb);
                    }
                }
                Part::JumpIfTrue(name) => {
                    let cond = if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            val
                        } else {
                            let zero = val.get_type().const_int(0, false);
                            builder.build_int_compare(IntPredicate::NE, val, zero, "tobool").unwrap()
                        }
                    } else if let Some(fval) = val_stack.pop_float() {
                        let zero = fval.get_type().const_float(0.0);
                        builder.build_float_compare(inkwell::FloatPredicate::ONE, fval, zero, "ftobool").unwrap()
                    } else {
                        self.bool_type.const_int(0, false)
                    };
                    if let Some(target_bb) = label_blocks.get(&name) {
                        let fallthrough_bb = self.context.append_basic_block(function, "fallthrough");
                        builder.build_conditional_branch(cond, *target_bb, fallthrough_bb).ok();
                        builder.position_at_end(fallthrough_bb);
                    }
                }
                Part::JumpIfFalse(name) => {
                    let is_true = if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            val
                        } else {
                            let zero = val.get_type().const_int(0, false);
                            builder.build_int_compare(IntPredicate::NE, val, zero, "to_bool").unwrap()
                        }
                    } else if let Some(fval) = val_stack.pop_float() {
                        let zero = fval.get_type().const_float(0.0);
                        builder.build_float_compare(inkwell::FloatPredicate::ONE, fval, zero, "ftobool").unwrap()
                    } else {
                        self.bool_type.const_int(0, false)
                    };
                    if let Some(target_bb) = label_blocks.get(&name) {
                        let fallthrough_bb = self.context.append_basic_block(function, "fallthrough");
                        builder.build_conditional_branch(is_true, fallthrough_bb, *target_bb).ok();
                        builder.position_at_end(fallthrough_bb);
                    }
                }
                Part::Try(name) => {
                    try_targets.push(name);
                }
                Part::EndTry => {
                    try_targets.pop();
                }
                Part::Throw => {
                    if let Some(target) = try_targets.last() {
                        if let Some(target_bb) = label_blocks.get(target) {
                            builder.build_unconditional_branch(*target_bb).ok();
                            let dead_bb = self.context.append_basic_block(function, "after_throw");
                            builder.position_at_end(dead_bb);
                        }
                    }
                }
                Part::TableSwitch { default, cases } => {
                    if let Some(val) = val_stack.pop_int() {
                        let val_i64 = if val.get_type() == self.i64_type {
                            val
                        } else {
                            builder.build_int_z_extend(val, self.i64_type, "switch_ext").unwrap_or(val)
                        };
                        if let Some(default_bb) = label_blocks.get(&default) {
                            let cases_bbs: Vec<(inkwell::values::IntValue<'ctx>, inkwell::basic_block::BasicBlock<'ctx>)> = cases
                                .iter()
                                .filter_map(|(c_val, target)| {
                                    label_blocks.get(target).map(|bb| (self.i64_type.const_int(*c_val as u64, false), *bb))
                                })
                                .collect();
                            builder.build_switch(val_i64, *default_bb, &cases_bbs).ok();
                            let dead_bb = self.context.append_basic_block(function, "after_switch");
                            builder.position_at_end(dead_bb);
                        }
                    }
                }
                Part::Halt => break,
                Part::BitwiseNot(_) => {
                    if let Some(val) = val_stack.pop_int() {
                        val_stack.push_int(builder.build_not(val, "not_tmp").unwrap());
                    }
                }
                Part::ReturnVoid => {
                    if let Some(current_bb) = builder.get_insert_block() {
            if current_bb.get_terminator().is_none() {
                builder.build_return(Some(&self.i8_type.const_int(0, false))).ok();
            }
        }
                }
                Part::PushLocal(name) => {
                    let alloca = locals_map.entry(name.clone()).or_insert_with(|| {
                        let ptr = builder.build_alloca(self.i64_type, &name).unwrap();
                        if name == "global_id" {
                            if let Ok(call) = builder.build_call(self.get_global_id_fn, &[engine_ptr.into()], "call_gid") {
                                if let inkwell::values::ValueKind::Basic(val) = call.try_as_basic_value() {
                                    let _ = builder.build_store(ptr, val.into_int_value());
                                }
                            }
                        } else if name == "thread_idx" {
                            if let Ok(call) = builder.build_call(self.get_thread_idx_fn, &[engine_ptr.into()], "call_tidx") {
                                if let inkwell::values::ValueKind::Basic(val) = call.try_as_basic_value() {
                                    let _ = builder.build_store(ptr, val.into_int_value());
                                }
                            }
                        } else if name == "block_idx" {
                            if let Ok(call) = builder.build_call(self.get_block_idx_fn, &[engine_ptr.into()], "call_bidx") {
                                if let inkwell::values::ValueKind::Basic(val) = call.try_as_basic_value() {
                                    let _ = builder.build_store(ptr, val.into_int_value());
                                }
                            }
                        }
                        ptr
                    });
                    let loaded = builder.build_load(self.i64_type, *alloca, "loc_load").unwrap().into_int_value();
                    if !name.starts_with("__") && local_is_float.get(&name) == Some(&true) {
                        let fval = builder.build_bit_cast(loaded, self.f64_type, "loc_load_f").unwrap().into_float_value();
                        val_stack.push_float(fval);
                    } else if !name.starts_with("__") && local_is_bool.get(&name) == Some(&true) {
                        let bval = builder.build_int_truncate(loaded, self.bool_type, "loc_load_b").unwrap();
                        val_stack.push_int(bval);
                    } else {
                        val_stack.push_int(loaded);
                    }
                }
                Part::StoreLocal(name) => {
                    let alloca = locals_map.entry(name.clone()).or_insert_with(|| {
                        builder.build_alloca(self.i64_type, "loc").unwrap()
                    });
                    if let Some(fval) = val_stack.pop_float() {
                        let is_flt = !name.starts_with("__");
                        local_is_float.insert(name.clone(), is_flt);
                        local_is_bool.insert(name.clone(), false);
                        let val_f64 = if fval.get_type() == self.f64_type {
                            fval
                        } else {
                            builder.build_float_ext(fval, self.f64_type, "loc_ext_f").unwrap()
                        };
                        let bitcast = builder.build_bit_cast(val_f64, self.i64_type, "f_to_i").unwrap().into_int_value();
                        builder.build_store(*alloca, bitcast).unwrap();
                    } else if let Some(ival) = val_stack.pop_int() {
                        local_is_float.insert(name.clone(), false);
                        let (val_i64, is_bool) = if ival.get_type() == self.bool_type {
                            (builder.build_int_z_extend(ival, self.i64_type, "loc_ext_b").unwrap(), !name.starts_with("__"))
                        } else if ival.get_type() == self.i64_type {
                            (ival, false)
                        } else {
                            (builder.build_int_s_extend(ival, self.i64_type, "loc_ext").unwrap(), false)
                        };
                        local_is_bool.insert(name.clone(), is_bool);
                        builder.build_store(*alloca, val_i64).unwrap();
                    }
                }
                Part::SpawnDetached(name) => {
                    let name_val = builder.build_global_string_ptr(&name, "str_spawn").unwrap();
                    let len_val = self.i64_type.const_int(name.len() as u64, false);
                    let _ = builder.build_call(self.spawn_detached_fn, &[name_val.as_pointer_value().into(), len_val.into()], "call_spawn");
                }
                Part::AllocStackStruct(_name) | Part::AllocStruct(_name) => {
                    let alloca = builder.build_alloca(self.i64_type, "struct_alloc").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "ptr_int").unwrap();
                    val_stack.push_int(ptr_int);
                }
                Part::GetStructField { offset, size, .. } => {
                    let base = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let base_ptr = builder.build_int_to_ptr(base, self.context.ptr_type(AddressSpace::from(0)), "base_ptr").unwrap();
                    let offset_val = self.i64_type.const_int(offset as u64, false);
                    let field_ptr = unsafe { builder.build_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
                    let ty = match size {
                        Size::S8 => self.i8_type,
                        Size::S16 => self.i16_type,
                        Size::S32 => self.i32_type,
                        _ => self.i64_type,
                    };
                    let loaded = builder.build_load(ty, field_ptr, "fld").unwrap();
                    val_stack.push_int(loaded.into_int_value());
                }
                Part::SetStructField { offset, .. } => {
                    if let Some(val) = val_stack.pop_int() {
                        if let Some(base) = val_stack.ints.last().cloned() {
                            let base_ptr = builder.build_int_to_ptr(base, self.context.ptr_type(AddressSpace::from(0)), "base_ptr").unwrap();
                            let offset_val = self.i64_type.const_int(offset as u64, false);
                            let field_ptr = unsafe { builder.build_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
                            builder.build_store(field_ptr, val).unwrap();
                        }
                    }
                }
                Part::GetStructFieldPtr { offset, .. } => {
                    if let Some(base) = val_stack.pop_int() {
                        let offset_val = self.i64_type.const_int(offset as u64, false);
                        val_stack.push_int(builder.build_int_add(base, offset_val, "ptr_add").unwrap());
                    }
                }
                Part::CallMethod { .. } => {}
                Part::UnaryMath(_size, math_type) => {
                    match math_type {
                        UnaryMathType::Abs => {
                            if let Some(val) = val_stack.pop_int() {
                                let zero = val.get_type().const_int(0, false);
                                let neg = builder.build_int_neg(val, "neg").unwrap();
                                let is_neg = builder.build_int_compare(IntPredicate::SLT, val, zero, "is_neg").unwrap();
                                let abs = builder.build_select(is_neg, neg, val, "abs").unwrap();
                                val_stack.push_int(abs.into_int_value());
                            }
                        }
                        UnaryMathType::Negate => {
                            if let Some(val) = val_stack.pop_int() {
                                val_stack.push_int(builder.build_int_neg(val, "neg").unwrap());
                            }
                        }
                        UnaryMathType::Increment => {
                            if let Some(val) = val_stack.pop_int() {
                                let one = val.get_type().const_int(1, false);
                                val_stack.push_int(builder.build_int_add(val, one, "inc").unwrap());
                            }
                        }
                        UnaryMathType::Decrement => {
                            if let Some(val) = val_stack.pop_int() {
                                let one = val.get_type().const_int(1, false);
                                val_stack.push_int(builder.build_int_sub(val, one, "dec").unwrap());
                            }
                        }
                        _ => {}
                    }
                }
                Part::FusedMultiplyAdd(_) => {
                    if val_stack.floats.len() >= 3 {
                        let c = val_stack.pop_float().unwrap();
                        let b = val_stack.pop_float().unwrap();
                        let a = val_stack.pop_float().unwrap();
                        let is_f64 = a.get_type() == self.f64_type;
                        let intrinsic_name = if is_f64 { "llvm.fma.f64" } else { "llvm.fma.f32" };
                        let f_type = if is_f64 { self.f64_type } else { self.f32_type };
                        let fma_fn = self.module.get_function(intrinsic_name)
                            .unwrap_or_else(|| self.module.add_function(
                                intrinsic_name,
                                f_type.fn_type(&[f_type.into(), f_type.into(), f_type.into()], false),
                                None,
                            ));
                        let res = builder.build_call(fma_fn, &[a.into(), b.into(), c.into()], "fma").unwrap();
                        if let inkwell::values::ValueKind::Basic(val) = res.try_as_basic_value() {
                            let fv = val.into_float_value();
                            if let Some(inst) = fv.as_instruction() {
                                let _ = inst.set_fast_math_flags(inkwell::values::FastMathFlags::all());
                            }
                            val_stack.push_float(fv);
                        }
                    }
                }
                Part::MemCopy { size } => {
                    if val_stack.ints.len() >= 2 {
                        let src_val = val_stack.pop_int().unwrap();
                        let dest_val = val_stack.pop_int().unwrap();
                        let dest_ptr = builder.build_int_to_ptr(dest_val, ptr_type, "dst_ptr").unwrap();
                        let src_ptr = builder.build_int_to_ptr(src_val, ptr_type, "src_ptr").unwrap();
                        let size_val = self.i64_type.const_int(size as u64, false);
                        let _ = builder.build_memcpy(dest_ptr, 8, src_ptr, 8, size_val);
                    }
                }
                Part::MemSet { value, size } => {
                    if let Some(dest_val) = val_stack.pop_int() {
                        let dest_ptr = builder.build_int_to_ptr(dest_val, ptr_type, "dst_ptr").unwrap();
                        let val_u8 = self.i8_type.const_int(value as u64, false);
                        let size_val = self.i64_type.const_int(size as u64, false);
                        let _ = builder.build_memset(dest_ptr, 8, val_u8, size_val);
                    }
                }
                Part::Bitcast(_from_sz, to_sz) => {
                    if let Some(fval) = val_stack.pop_float() {
                        let to_ty = match to_sz {
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let ival = builder.build_bit_cast(fval, to_ty, "f2i_cast").unwrap().into_int_value();
                        val_stack.push_int(ival);
                    } else if let Some(ival) = val_stack.pop_int() {
                        let to_ty = match to_sz {
                            Size::S32 => self.f32_type,
                            _ => self.f64_type,
                        };
                        let fval = builder.build_bit_cast(ival, to_ty, "i2f_cast").unwrap().into_float_value();
                        val_stack.push_float(fval);
                    }
                }
                Part::DataStackAlloc { size, .. } => {
                    let array_ty = self.i8_type.array_type(size as u32);
                    let alloca = builder.build_alloca(array_ty, "ds_alloc").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "ds_ptr").unwrap();
                    val_stack.push_int(ptr_int);
                }
                Part::DataStackPush { .. } => {}
                Part::DataStackPop { .. } => {}
                Part::BufferAppend { size, .. } => {
                    if let Some(val) = val_stack.pop_int() {
                        if let Some(buf_ptr_int) = val_stack.ints.last().cloned() {
                            let buf_ptr = builder.build_int_to_ptr(buf_ptr_int, ptr_type, "buf_ptr").unwrap();
                            let ty = match size {
                                Size::S8 => self.i8_type,
                                Size::S16 => self.i16_type,
                                Size::S32 => self.i32_type,
                                _ => self.i64_type,
                            };
                            let val_typed = if val.get_type() == ty {
                                val
                            } else {
                                builder.build_int_truncate(val, ty, "trunc_buf").unwrap_or(val)
                            };
                            builder.build_store(buf_ptr, val_typed).ok();
                        }
                    }
                }
                Part::BufferGet { size } => {
                    if val_stack.ints.len() >= 2 {
                        let idx = val_stack.pop_int().unwrap();
                        let base_int = val_stack.pop_int().unwrap();
                        let base_ptr = builder.build_int_to_ptr(base_int, ptr_type, "base_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let elem_ptr = unsafe { builder.build_gep(ty, base_ptr, &[idx], "buf_gep").unwrap() };
                        let loaded = builder.build_load(ty, elem_ptr, "buf_elem").unwrap();
                        val_stack.push_int(loaded.into_int_value());
                    }
                }
                Part::BufferSet { size } => {
                    if val_stack.ints.len() >= 3 {
                        let val = val_stack.pop_int().unwrap();
                        let idx = val_stack.pop_int().unwrap();
                        let base_int = val_stack.pop_int().unwrap();
                        let base_ptr = builder.build_int_to_ptr(base_int, ptr_type, "base_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let elem_ptr = unsafe { builder.build_gep(ty, base_ptr, &[idx], "buf_gep").unwrap() };
                        builder.build_store(elem_ptr, val).ok();
                    }
                }
                Part::BufferLen { .. } => {
                    val_stack.push_int(self.i64_type.const_int(0, false));
                }
                Part::AllocRaw { size, .. } => {
                    let array_ty = self.i8_type.array_type(size as u32);
                    let alloca = builder.build_alloca(array_ty, "alloc_raw").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "alloc_raw_ptr").unwrap();
                    val_stack.push_int(ptr_int);
                }
                Part::FreeRaw => {}
                Part::LoadPtr(size) => {
                    if let Some(addr_int) = val_stack.pop_int() {
                        let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "load_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let loaded = builder.build_load(ty, ptr, "loaded_val").unwrap().into_int_value();
                        let ext = if ty == self.i64_type {
                            loaded
                        } else {
                            builder.build_int_z_extend(loaded, self.i64_type, "loaded_ext").unwrap_or(loaded)
                        };
                        val_stack.push_int(ext);
                    }
                }
                Part::StorePtr(size) => {
                    if val_stack.ints.len() >= 2 {
                        let val = val_stack.pop_int().unwrap();
                        let addr_int = val_stack.pop_int().unwrap();
                        let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "store_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let val_typed = if val.get_type() == ty {
                            val
                        } else if val.get_type().get_bit_width() < ty.get_bit_width() {
                            builder.build_int_z_extend(val, ty, "store_zext").unwrap_or(val)
                        } else {
                            builder.build_int_truncate(val, ty, "store_trunc").unwrap_or(val)
                        };
                        builder.build_store(ptr, val_typed).ok();
                    }
                }
                Part::VectorLoad { size, lanes } => {
                    if let Some(addr_int) = val_stack.pop_int() {
                        let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "vec_ptr").unwrap();
                        let is_float = size == Size::S32 || size == Size::S64;
                        if is_float {
                            let elem_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                            let vec_ty = elem_ty.vec_type(lanes as u32);
                            if let Ok(loaded) = builder.build_load(vec_ty, ptr, "v_load") {
                                vector_values.push(loaded.into_vector_value());
                            }
                        } else {
                            let elem_ty = match size {
                                Size::S8 => self.i8_type,
                                Size::S16 => self.i16_type,
                                Size::S32 => self.i32_type,
                                _ => self.i64_type,
                            };
                            let vec_ty = elem_ty.vec_type(lanes as u32);
                            if let Ok(loaded) = builder.build_load(vec_ty, ptr, "v_load") {
                                vector_values.push(loaded.into_vector_value());
                            }
                        }
                    }
                }
                Part::VectorStore { .. } => {
                    if let Some(vec_val) = vector_values.pop() {
                        if let Some(addr_int) = val_stack.pop_int() {
                            let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "vec_ptr").unwrap();
                            builder.build_store(ptr, vec_val).ok();
                        }
                    }
                }
                Part::VectorOp { size, lanes, op } => {
                    let is_float = size == Size::S32 || size == Size::S64;
                    if op == crate::builder::part::VectorOpType::Fma {
                        if vector_values.len() >= 3 {
                            let c = vector_values.pop().unwrap();
                            let b = vector_values.pop().unwrap();
                            let a = vector_values.pop().unwrap();
                            let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                            let vec_ty = f_ty.vec_type(lanes as u32);
                            let intrinsic = if size == Size::S64 {
                                format!("llvm.fma.v{}f64", lanes)
                            } else {
                                format!("llvm.fma.v{}f32", lanes)
                            };
                            let fma_fn = self.module.get_function(&intrinsic)
                                .unwrap_or_else(|| self.module.add_function(
                                    &intrinsic,
                                    vec_ty.fn_type(&[vec_ty.into(), vec_ty.into(), vec_ty.into()], false),
                                    None,
                                ));
                            let res = builder.build_call(fma_fn, &[a.into(), b.into(), c.into()], "vec_fma").unwrap();
                            if let inkwell::values::ValueKind::Basic(val) = res.try_as_basic_value() {
                                vector_values.push(val.into_vector_value());
                            }
                        }
                    } else if vector_values.len() >= 2 {
                        let rhs = vector_values.pop().unwrap();
                        let lhs = vector_values.pop().unwrap();
                        if is_float {
                            let res = match op {
                                crate::builder::part::VectorOpType::Add => builder.build_float_add(lhs, rhs, "v_add").ok(),
                                crate::builder::part::VectorOpType::Sub => builder.build_float_sub(lhs, rhs, "v_sub").ok(),
                                crate::builder::part::VectorOpType::Mul => builder.build_float_mul(lhs, rhs, "v_mul").ok(),
                                crate::builder::part::VectorOpType::Div => builder.build_float_div(lhs, rhs, "v_div").ok(),
                                crate::builder::part::VectorOpType::Min => {
                                    let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                                    let vec_ty = f_ty.vec_type(lanes as u32);
                                    let intrinsic = if size == Size::S64 { format!("llvm.minnum.v{}f64", lanes) } else { format!("llvm.minnum.v{}f32", lanes) };
                                    let min_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(min_fn, &[lhs.into(), rhs.into()], "v_min").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Max => {
                                    let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                                    let vec_ty = f_ty.vec_type(lanes as u32);
                                    let intrinsic = if size == Size::S64 { format!("llvm.maxnum.v{}f64", lanes) } else { format!("llvm.maxnum.v{}f32", lanes) };
                                    let max_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(max_fn, &[lhs.into(), rhs.into()], "v_max").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Dot => {
                                    let mul = builder.build_float_mul(lhs, rhs, "v_dot_mul").ok()?;
                                    let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                                    let vec_ty = f_ty.vec_type(lanes as u32);
                                    let mut sum = builder.build_extract_element(mul, self.i32_type.const_int(0, false), "d0").ok()?.into_float_value();
                                    for l in 1..lanes {
                                        let elem = builder.build_extract_element(mul, self.i32_type.const_int(l as u64, false), &format!("d{}", l)).ok()?.into_float_value();
                                        sum = builder.build_float_add(sum, elem, "dsum").ok()?;
                                    }
                                    let mut vec_res = vec_ty.get_undef();
                                    for l in 0..lanes {
                                        vec_res = builder.build_insert_element(vec_res, sum, self.i32_type.const_int(l as u64, false), &format!("v_ins{}", l)).ok()?;
                                    }
                                    Some(vec_res)
                                },
                                _ => builder.build_float_add(lhs, rhs, "v_add").ok(),
                            };
                            if let Some(r) = res {
                                vector_values.push(r);
                            }
                        } else {
                            let elem_ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                            let vec_ty = elem_ty.vec_type(lanes as u32);
                            let res = match op {
                                crate::builder::part::VectorOpType::Add => builder.build_int_add(lhs, rhs, "v_iadd").ok(),
                                crate::builder::part::VectorOpType::Sub => builder.build_int_sub(lhs, rhs, "v_isub").ok(),
                                crate::builder::part::VectorOpType::Mul => builder.build_int_mul(lhs, rhs, "v_imul").ok(),
                                crate::builder::part::VectorOpType::Div => builder.build_int_signed_div(lhs, rhs, "v_idiv").ok(),
                                crate::builder::part::VectorOpType::Min => {
                                    let intrinsic = match size { Size::S8 => format!("llvm.smin.v{}i8", lanes), Size::S16 => format!("llvm.smin.v{}i16", lanes), Size::S32 => format!("llvm.smin.v{}i32", lanes), _ => format!("llvm.smin.v{}i64", lanes) };
                                    let min_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(min_fn, &[lhs.into(), rhs.into()], "v_imin").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Max => {
                                    let intrinsic = match size { Size::S8 => format!("llvm.smax.v{}i8", lanes), Size::S16 => format!("llvm.smax.v{}i16", lanes), Size::S32 => format!("llvm.smax.v{}i32", lanes), _ => format!("llvm.smax.v{}i64", lanes) };
                                    let max_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(max_fn, &[lhs.into(), rhs.into()], "v_imax").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Dot => {
                                    let mul = builder.build_int_mul(lhs, rhs, "v_idot_mul").ok()?;
                                    let mut sum = builder.build_extract_element(mul, self.i32_type.const_int(0, false), "id0").ok()?.into_int_value();
                                    for l in 1..lanes {
                                        let elem = builder.build_extract_element(mul, self.i32_type.const_int(l as u64, false), &format!("id{}", l)).ok()?.into_int_value();
                                        sum = builder.build_int_add(sum, elem, "idsum").ok()?;
                                    }
                                    let mut vec_res = vec_ty.get_undef();
                                    for l in 0..lanes {
                                        vec_res = builder.build_insert_element(vec_res, sum, self.i32_type.const_int(l as u64, false), &format!("v_iins{}", l)).ok()?;
                                    }
                                    Some(vec_res)
                                },
                                _ => builder.build_int_add(lhs, rhs, "v_iadd").ok(),
                            };
                            if let Some(r) = res {
                                vector_values.push(r);
                            }
                        }
                    }
                }
                Part::WorkgroupBarrier => {
                    builder.build_fence(inkwell::AtomicOrdering::AcquireRelease, false, "fence").ok();
                }
                Part::AllocSharedMemory { size, .. } | Part::DeviceHeapAlloc { bytes: size } => {
                    let array_ty = self.i8_type.array_type(size as u32);
                    let alloca = builder.build_alloca(array_ty, "shared_mem").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "shared_ptr").unwrap();
                    val_stack.push_int(ptr_int);
                }
                Part::Call(name, args) | Part::CallStd { name, args } => {
                    let func_opt = self.get_or_declare_std_function(&name)
                        .or_else(|| self.module.get_function(&name));
                    if let Some(fn_val) = func_opt {
                        let fn_type = fn_val.get_type();
                        let param_types = fn_type.get_param_types();
                        let mut call_args: Vec<inkwell::values::BasicMetadataValueEnum<'ctx>> = Vec::new();
                        if args.is_empty() {
                            let mut popped = Vec::new();
                            for ty in param_types.iter().rev() {
                                let is_flt = val_stack.pop_is_float();
                                if ty.is_float_type() {
                                    let f_opt = match is_flt {
                                        Some(true) => val_stack.floats.pop(),
                                        Some(false) => val_stack.ints.pop().map(|iv| {
                                            let iv64 = if iv.get_type().get_bit_width() < 64 {
                                                builder.build_int_s_extend(iv, self.i64_type, "i2f_sext").unwrap()
                                            } else {
                                                iv
                                            };
                                            builder.build_bit_cast(iv64, self.f64_type, "i2f_bc").unwrap().into_float_value()
                                        }),
                                        None => None,
                                    };
                                    if let Some(f) = f_opt {
                                        let f_cast = if f.get_type() == ty.into_float_type() {
                                            f
                                        } else if ty.into_float_type() == self.f64_type {
                                            builder.build_float_ext(f, self.f64_type, "fext").unwrap()
                                        } else {
                                            builder.build_float_trunc(f, self.f32_type, "ftrunc").unwrap()
                                        };
                                        popped.push(f_cast.into());
                                    } else {
                                        popped.push(ty.into_float_type().const_float(0.0).into());
                                    }
                                } else if ty.is_int_type() {
                                    let iv_opt = match is_flt {
                                        Some(false) => val_stack.ints.pop(),
                                        Some(true) => val_stack.floats.pop().map(|f| {
                                            let f64_v = if f.get_type() == self.f64_type {
                                                f
                                            } else {
                                                builder.build_float_ext(f, self.f64_type, "f2i_ext").unwrap()
                                            };
                                            builder.build_bit_cast(f64_v, self.i64_type, "f2i_bc").unwrap().into_int_value()
                                        }),
                                        None => None,
                                    };
                                    if let Some(iv) = iv_opt {
                                        let target_ity = ty.into_int_type();
                                        let iv_cast = if iv.get_type() == target_ity {
                                            iv
                                        } else if iv.get_type().get_bit_width() == 1 {
                                            builder.build_int_z_extend(iv, target_ity, "zext").unwrap()
                                        } else if iv.get_type().get_bit_width() < target_ity.get_bit_width() {
                                            builder.build_int_s_extend(iv, target_ity, "sext").unwrap()
                                        } else {
                                            builder.build_int_truncate(iv, target_ity, "itrunc").unwrap()
                                        };
                                        popped.push(iv_cast.into());
                                    } else {
                                        popped.push(ty.into_int_type().const_int(0, false).into());
                                    }
                                } else if ty.is_pointer_type() {
                                    let iv_opt = match is_flt {
                                        Some(false) => val_stack.ints.pop(),
                                        _ => None,
                                    };
                                    if let Some(iv) = iv_opt {
                                        let p = builder.build_int_to_ptr(iv, ptr_type, "i2p").unwrap();
                                        popped.push(p.into());
                                    } else {
                                        popped.push(ptr_type.const_null().into());
                                    }
                                }
                            }
                            popped.reverse();
                            call_args = popped;
                        } else {
                            for arg in args {
                                match arg {
                                    Part::Integer(sz, val, is_s) => {
                                        let it = match sz {
                                            Size::S8 => self.i8_type,
                                            Size::S16 => self.i16_type,
                                            Size::S32 => self.i32_type,
                                            Size::S128 => self.i128_type,
                                            _ => self.i64_type,
                                        };
                                        call_args.push(it.const_int(val, is_s).into());
                                    }
                                    Part::Decimal(sz, val) => {
                                        let ft = if sz == Size::S32 { self.f32_type } else { self.f64_type };
                                        call_args.push(ft.const_float(val).into());
                                    }
                                    Part::PushLocal(loc_name) => {
                                        if let Some(loc_ptr) = locals_map.get(&loc_name) {
                                            let is_flt = local_is_float.get(&loc_name).copied().unwrap_or(false);
                                            if is_flt {
                                                let ld = builder.build_load(self.f64_type, *loc_ptr, "arg_ld_f").unwrap();
                                                call_args.push(ld.into());
                                            } else {
                                                let ld = builder.build_load(self.i64_type, *loc_ptr, "arg_ld_i").unwrap();
                                                call_args.push(ld.into());
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }

                        let call_res = builder.build_call(fn_val, &call_args, "call_out").unwrap();
                        match call_res.try_as_basic_value() {
                            inkwell::values::ValueKind::Basic(val) => {
                                if val.is_float_value() {
                                    val_stack.push_float(val.into_float_value());
                                } else if val.is_int_value() {
                                    val_stack.push_int(val.into_int_value());
                                } else if val.is_pointer_value() {
                                    let p_int = builder.build_ptr_to_int(val.into_pointer_value(), self.i64_type, "p2i").unwrap();
                                    val_stack.push_int(p_int);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        if let Some(current_bb) = builder.get_insert_block() {
            if current_bb.get_terminator().is_none() {
                builder.build_return(Some(&self.i8_type.const_int(0, false))).ok();
            }
        }

        Some(function)
    }

    pub fn compile_paper_function_pure(
        &self,
        paper: &Paper,
    ) -> Option<FunctionValue<'ctx>> {
        let mut val_stack = DualStack::new();
        let mut vector_values: Vec<inkwell::values::VectorValue<'ctx>> = vec![];
        let mut locals_map: std::collections::HashMap<String, inkwell::values::PointerValue<'ctx>> = std::collections::HashMap::new();

        let pure_fn_type = self.i64_type.fn_type(&[], false);
        let function = if let Some(existing) = self.module.get_function(paper.name.as_str()) {
            if existing.count_basic_blocks() > 0 {
                return Some(existing);
            }
            existing
        } else {
            self.module.add_function(paper.name.as_str(), pure_fn_type, None)
        };

        let nounwind_id = inkwell::attributes::Attribute::get_named_enum_kind_id("nounwind");
        if nounwind_id != 0 {
            function.add_attribute(
                inkwell::attributes::AttributeLoc::Function,
                self.context.create_enum_attribute(nounwind_id, 0),
            );
        }
        let willreturn_id = inkwell::attributes::Attribute::get_named_enum_kind_id("willreturn");
        if willreturn_id != 0 {
            function.add_attribute(
                inkwell::attributes::AttributeLoc::Function,
                self.context.create_enum_attribute(willreturn_id, 0),
            );
        }
        let nofree_id = inkwell::attributes::Attribute::get_named_enum_kind_id("nofree");
        if nofree_id != 0 {
            function.add_attribute(
                inkwell::attributes::AttributeLoc::Function,
                self.context.create_enum_attribute(nofree_id, 0),
            );
        }
        function.set_call_conventions(inkwell::llvm_sys::LLVMCallConv::LLVMFastCallConv as u32);

        for i in 0..function.count_params() {
            let param = function.get_nth_param(i).unwrap();
            if param.is_pointer_value() {
                let noalias_id = inkwell::attributes::Attribute::get_named_enum_kind_id("noalias");
                if noalias_id != 0 {
                    function.add_attribute(
                        inkwell::attributes::AttributeLoc::Param(i),
                        self.context.create_enum_attribute(noalias_id, 0),
                    );
                }
            }
        }

        let basic_block = self.context.append_basic_block(function, "entry");

        let alias_domain = self.context.metadata_node(&[
            self.context.metadata_string("iris_domain").into(),
        ]);
        let alias_scope = self.context.metadata_node(&[
            self.context.metadata_string("iris_struct_scope").into(),
            alias_domain.into(),
        ]);
        let alias_scope_list = self.context.metadata_node(&[alias_scope.into()]);
        let alias_scope_kind = self.context.get_kind_id("alias.scope");

        let entry_builder = self.context.create_builder();
        entry_builder.position_at_end(basic_block);
        for part in &paper.parts {
            match part {
                Part::PushLocal(name) | Part::StoreLocal(name) => {
                    if name != "global_id" && name != "thread_idx" && name != "block_idx" {
                        locals_map.entry(name.clone()).or_insert_with(|| {
                            entry_builder.build_alloca(self.i64_type, name).unwrap()
                        });
                    }
                }
                _ => {}
            }
        }
        let mut label_blocks: std::collections::HashMap<String, inkwell::basic_block::BasicBlock<'ctx>> = std::collections::HashMap::new();
        for part in &paper.parts {
            if let Part::Label(name) = part {
                if !label_blocks.contains_key(name) {
                    let bb = self.context.append_basic_block(function, name.as_str());
                    label_blocks.insert(name.clone(), bb);
                }
            }
        }

        let builder = self.context.create_builder();
        builder.position_at_end(basic_block);
        let mut local_is_float: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut local_is_bool: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut try_targets: Vec<String> = Vec::new();

        let ptr_type = self.context.ptr_type(AddressSpace::from(0));
        let puts_fn = self.module.get_function("puts")
            .unwrap_or_else(|| self.module.add_function("puts", self.i32_type.fn_type(&[ptr_type.into()], false), None));
        let printf_fn = self.module.get_function("printf")
            .unwrap_or_else(|| self.module.add_function("printf", self.i32_type.fn_type(&[ptr_type.into()], true), None));

        for part in paper.parts.clone() {
            match part {
                Part::Print => {
                    if let Some(fval) = val_stack.pop_float() {
                        let print_dec_fn = self.get_or_declare_std_function("__iris_std_io_println_dec").unwrap();
                        let fval_f64 = if fval.get_type() == self.f64_type {
                            fval
                        } else {
                            builder.build_float_ext(fval, self.f64_type, "ext_f64").unwrap()
                        };
                        let _ = builder.build_call(print_dec_fn, &[fval_f64.into()], "call_print_dec");
                    } else if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            let true_str = builder.build_global_string_ptr("true", "str_true").unwrap();
                            let false_str = builder.build_global_string_ptr("false", "str_false").unwrap();
                            let selected = builder.build_select(val, true_str.as_pointer_value(), false_str.as_pointer_value(), "bool_str").unwrap();
                            let _ = builder.build_call(puts_fn, &[selected.into()], "puts_call");
                        } else {
                            let fmt = builder.build_global_string_ptr("%ld\n", "fmt_i64").unwrap();
                            let val_i64 = if val.get_type() == self.i64_type {
                                val
                            } else {
                                builder.build_int_s_extend(val, self.i64_type, "ext_i64").unwrap()
                            };
                            let _ = builder.build_call(printf_fn, &[fmt.as_pointer_value().into(), val_i64.into()], "printf_call");
                        }
                    }
                },
                Part::String(s) => {
                    let str_val = builder.build_global_string_ptr(&s, "str_lit").unwrap();
                    let _ = builder.build_call(puts_fn, &[str_val.as_pointer_value().into()], "puts_call");
                },
                Part::Integer(size, value, unsigned) => {
                    match size {
                        Size::S8 => val_stack.push_int(self.i8_type.const_int(value, unsigned)),
                        Size::S16 => val_stack.push_int(self.i16_type.const_int(value, unsigned)),
                        Size::S32 => val_stack.push_int(self.i32_type.const_int(value, unsigned)),
                        Size::S64 => val_stack.push_int(self.i64_type.const_int(value, unsigned)),
                        Size::S128 => val_stack.push_int(self.i128_type.const_int(value, unsigned)),
                    }
                },
                Part::CalculateInteger(_size, mode) => {
                    let rhs = if let Some(i) = val_stack.pop_int() {
                        i
                    } else if let Some(f) = val_stack.pop_float() {
                        builder.build_float_to_signed_int(f, self.i64_type, "f2i_rhs").unwrap()
                    } else {
                        self.i64_type.const_int(0, false)
                    };
                    let lhs = if let Some(i) = val_stack.pop_int() {
                        i
                    } else if let Some(f) = val_stack.pop_float() {
                        builder.build_float_to_signed_int(f, self.i64_type, "f2i_lhs").unwrap()
                    } else {
                        self.i64_type.const_int(0, false)
                    };
                    let lhs_bits = lhs.get_type().get_bit_width();
                    let rhs_bits = rhs.get_type().get_bit_width();
                    let (lhs, rhs) = if lhs_bits < rhs_bits {
                        (builder.build_int_s_extend(lhs, rhs.get_type(), "sext_l").unwrap(), rhs)
                    } else if rhs_bits < lhs_bits {
                        (lhs, builder.build_int_s_extend(rhs, lhs.get_type(), "sext_r").unwrap())
                    } else {
                        (lhs, rhs)
                    };
                    match mode {
                        IntegerCalculateType::Add => val_stack.push_int(builder.build_int_add(lhs, rhs, "add_tmp").unwrap()),
                        IntegerCalculateType::Sub => val_stack.push_int(builder.build_int_sub(lhs, rhs, "sub_tmp").unwrap()),
                        IntegerCalculateType::Mul => val_stack.push_int(builder.build_int_mul(lhs, rhs, "mul_tmp").unwrap()),
                        IntegerCalculateType::Div(unsigned) => {
                            if unsigned {
                                val_stack.push_int(builder.build_int_unsigned_div(lhs, rhs, "div_tmp").unwrap())
                            } else {
                                val_stack.push_int(builder.build_int_signed_div(lhs, rhs, "div_tmp").unwrap())
                            }
                        },
                        IntegerCalculateType::Rem(unsigned) => {
                            if unsigned {
                                val_stack.push_int(builder.build_int_unsigned_rem(lhs, rhs, "rem_tmp").unwrap())
                            } else {
                                val_stack.push_int(builder.build_int_signed_rem(lhs, rhs, "rem_tmp").unwrap())
                            }
                        }
                    }
                },
                Part::ComparisonInteger(mode, unsigned, _size) => {
                    let rhs = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let lhs = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let lhs_bits = lhs.get_type().get_bit_width();
                    let rhs_bits = rhs.get_type().get_bit_width();
                    let (lhs, rhs) = if lhs_bits < rhs_bits {
                        let lhs_ext = if unsigned {
                            builder.build_int_z_extend(lhs, rhs.get_type(), "zext_l").unwrap()
                        } else {
                            builder.build_int_s_extend(lhs, rhs.get_type(), "sext_l").unwrap()
                        };
                        (lhs_ext, rhs)
                    } else if rhs_bits < lhs_bits {
                        let rhs_ext = if unsigned {
                            builder.build_int_z_extend(rhs, lhs.get_type(), "zext_r").unwrap()
                        } else {
                            builder.build_int_s_extend(rhs, lhs.get_type(), "sext_r").unwrap()
                        };
                        (lhs, rhs_ext)
                    } else {
                        (lhs, rhs)
                    };
                    match mode {
                        IntegerComparisonType::Equal => {
                            val_stack.push_int(builder.build_int_compare(IntPredicate::EQ, lhs, rhs, "eq_tmp").unwrap());
                        },
                        IntegerComparisonType::NotEqual => {
                            val_stack.push_int(builder.build_int_compare(IntPredicate::NE, lhs, rhs, "ne_tmp").unwrap());
                        },
                        IntegerComparisonType::Greater => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::UGT} else {IntPredicate::SGT}, lhs, rhs, "g_tmp").unwrap());
                        },
                        IntegerComparisonType::GreaterEqual => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::UGE} else {IntPredicate::SGE}, lhs, rhs, "ge_tmp").unwrap());
                        },
                        IntegerComparisonType::Less => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::ULT} else {IntPredicate::SLT}, lhs, rhs, "l_tmp").unwrap());
                        },
                        IntegerComparisonType::LessEqual => {
                            val_stack.push_int(builder.build_int_compare(if unsigned {IntPredicate::ULE} else {IntPredicate::SLE}, lhs, rhs, "le_tmp").unwrap());
                        }
                    }
                },
                Part::ResizeInteger(current_size, to_size, z_or_s) => {
                    let value = val_stack.pop_int().unwrap();
                    fn size_to_type<'a>(size: Size, rfc: &RuntimeFunctionCompiler<'a>) -> IntType<'a> {
                        match size {
                            Size::S8 => rfc.i8_type,
                            Size::S16 => rfc.i16_type,
                            Size::S32 => rfc.i32_type,
                            Size::S64 => rfc.i64_type,
                            Size::S128 => rfc.i128_type,
                        }
                    }
                    let to_type = size_to_type(to_size, self);
                    if current_size < to_size {
                        if z_or_s {
                            val_stack.push_int(builder.build_int_z_extend(value, to_type, "tmp_rsz").unwrap())
                        } else {
                            val_stack.push_int(builder.build_int_s_extend(value, to_type, "tmp_rsz").unwrap())
                        }
                    } else if current_size > to_size {
                        val_stack.push_int(builder.build_int_truncate(value, to_type, "tmp_rsz").unwrap())
                    } else {
                        val_stack.push_int(value);
                    }
                },
                Part::IntegerToDecimal(unsigned, mode) => {
                    let value = val_stack.pop_int().unwrap();
                    let float_type = match mode { Size::S32 => self.f32_type, Size::S64 => self.f64_type, _ => unreachable!() };
                    val_stack.push_float(
                        if unsigned { builder.build_unsigned_int_to_float(value, float_type, "tmp_i2f").unwrap() }
                        else { builder.build_signed_int_to_float(value, float_type, "tmp_i2f").unwrap() }
                    );
                },
                Part::ReturnInteger => {
                    if let Some(val) = val_stack.pop_int() {
                        let ret_val = if val.get_type() == self.i64_type {
                            val
                        } else {
                            builder.build_int_s_extend(val, self.i64_type, "ret_ext").unwrap()
                        };
                        builder.build_return(Some(&ret_val)).ok();
                    } else {
                        builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
                    }
                },
                Part::Decimal(size, value) => {
                    match size {
                        Size::S32 => val_stack.push_float(self.f32_type.const_float(value)),
                        Size::S64 => val_stack.push_float(self.f64_type.const_float(value)),
                        _ => {}
                    }
                },
                Part::CalculateDecimal(_size, mode) => {
                    let rhs = if let Some(f) = val_stack.pop_float() {
                        f
                    } else if let Some(i) = val_stack.pop_int() {
                        builder.build_signed_int_to_float(i, self.f64_type, "i2f_rhs").unwrap()
                    } else {
                        unreachable!()
                    };
                    let lhs = if let Some(f) = val_stack.pop_float() {
                        f
                    } else if let Some(i) = val_stack.pop_int() {
                        builder.build_signed_int_to_float(i, self.f64_type, "i2f_lhs").unwrap()
                    } else {
                        unreachable!()
                    };
                    let res = match mode {
                        DecimalCalculateType::Add => builder.build_float_add(lhs, rhs, "add_tmp").unwrap(),
                        DecimalCalculateType::Sub => builder.build_float_sub(lhs, rhs, "sub_tmp").unwrap(),
                        DecimalCalculateType::Mul => builder.build_float_mul(lhs, rhs, "mul_tmp").unwrap(),
                        DecimalCalculateType::Div => builder.build_float_div(lhs, rhs, "div_tmp").unwrap(),
                        DecimalCalculateType::Rem => builder.build_float_rem(lhs, rhs, "rem_tmp").unwrap(),
                    };
                    if let Some(inst) = res.as_instruction() {
                        let _ = inst.set_fast_math_flags(inkwell::values::FastMathFlags::all());
                    }
                    val_stack.push_float(res);
                },
                Part::DecimalNegative => {
                    let value = val_stack.pop_float().unwrap();
                    let res = builder.build_float_neg(value, "neg_tmp").unwrap();
                    if let Some(inst) = res.as_instruction() {
                        let _ = inst.set_fast_math_flags(inkwell::values::FastMathFlags::all());
                    }
                    val_stack.push_float(res);
                },
                Part::ComparisonDecimal(mode, ordered) => {
                    let rhs = val_stack.pop_float().unwrap();
                    let lhs = val_stack.pop_float().unwrap();
                    let res = match mode {
                        DecimalComparisonType::Equal => builder.build_float_compare(if ordered { FloatPredicate::OEQ } else { FloatPredicate::UEQ }, lhs, rhs, "eq_tmp").unwrap(),
                        DecimalComparisonType::NotEqual => builder.build_float_compare(if ordered { FloatPredicate::ONE } else { FloatPredicate::UNE }, lhs, rhs, "ne_tmp").unwrap(),
                        DecimalComparisonType::Greater => builder.build_float_compare(if ordered { FloatPredicate::OGT } else { FloatPredicate::UGT }, lhs, rhs, "gt_tmp").unwrap(),
                        DecimalComparisonType::GreaterEqual => builder.build_float_compare(if ordered { FloatPredicate::OGE } else { FloatPredicate::UGE }, lhs, rhs, "ge_tmp").unwrap(),
                        DecimalComparisonType::Less => builder.build_float_compare(if ordered { FloatPredicate::OLT } else { FloatPredicate::ULT }, lhs, rhs, "lt_tmp").unwrap(),
                        DecimalComparisonType::LessEqual => builder.build_float_compare(if ordered { FloatPredicate::OLE } else { FloatPredicate::ULE }, lhs, rhs, "le_tmp").unwrap(),
                    };
                    if let Some(inst) = res.as_instruction() {
                        let _ = inst.set_fast_math_flags(inkwell::values::FastMathFlags::all());
                    }
                    val_stack.push_int(res);
                },
                Part::ResizeDecimal(extend) => {
                    let value = val_stack.pop_float().unwrap();
                    if extend {
                        val_stack.push_float(builder.build_float_ext(value, self.f64_type, "tmp_ext").unwrap());
                    } else {
                        val_stack.push_float(builder.build_float_trunc(value, self.f32_type, "tmp_trc").unwrap());
                    }
                },
                Part::DecimalToInteger(unsigned, mode) => {
                    let value = val_stack.pop_float().unwrap();
                    let int_type = match mode {
                        Size::S8 => self.i8_type,
                        Size::S16 => self.i16_type,
                        Size::S32 => self.i32_type,
                        Size::S64 => self.i64_type,
                        Size::S128 => self.i128_type,
                    };
                    val_stack.push_int(
                        if unsigned { builder.build_float_to_unsigned_int(value, int_type, "tmp_i2f").unwrap() }
                        else { builder.build_float_to_signed_int(value, int_type, "tmp_i2f").unwrap() }
                    );
                },
                Part::BinaryOperation(mode) => {
                    let rhs = val_stack.pop_int().unwrap();
                    let lhs = val_stack.pop_int().unwrap();
                    match mode {
                        BinaryOperationType::LShift => val_stack.push_int(builder.build_left_shift(lhs, rhs, "ls").unwrap()),
                        BinaryOperationType::RShift(sg) => val_stack.push_int(builder.build_right_shift(lhs, rhs, sg, "ls").unwrap()),
                        BinaryOperationType::And => val_stack.push_int(builder.build_and(lhs, rhs, "and_tmp").unwrap()),
                        BinaryOperationType::Or => val_stack.push_int(builder.build_or(lhs, rhs, "or_tmp").unwrap()),
                        BinaryOperationType::Xor => val_stack.push_int(builder.build_xor(lhs, rhs, "xor_tmp").unwrap()),
                    }
                },
                Part::Bool(value) => {
                    val_stack.push_int(self.bool_type.const_int(if value {1} else {0}, false));
                },
                Part::Pop => {
                    let _ = val_stack.pop_int();
                },
                Part::Dup => {
                    if let Some(top) = val_stack.ints.last().cloned() {
                        val_stack.push_int(top);
                    }
                },
                Part::Swap => {
                    let len = val_stack.ints.len();
                    if len >= 2 {
                        val_stack.ints.swap(len - 1, len - 2);
                    }
                },
                Part::RotateThree => {
                    let len = val_stack.ints.len();
                    if len >= 3 {
                        let c = val_stack.pop_int().unwrap();
                        let b = val_stack.pop_int().unwrap();
                        let a = val_stack.pop_int().unwrap();
                        val_stack.push_int(b);
                        val_stack.push_int(c);
                        val_stack.push_int(a);
                    }
                },
                Part::PushNull => {
                    val_stack.push_int(self.i64_type.const_int(0, false));
                },
                Part::Nop => {},
                Part::Label(name) => {
                    if let Some(target_bb) = label_blocks.get(&name) {
                        if let Some(current_bb) = builder.get_insert_block() {
                            if current_bb.get_terminator().is_none() {
                                builder.build_unconditional_branch(*target_bb).ok();
                            } else {
                                val_stack.clear();
                            }
                        }
                        builder.position_at_end(*target_bb);
                    }
                },
                Part::Jump(name) => {
                    if let Some(target_bb) = label_blocks.get(&name) {
                        builder.build_unconditional_branch(*target_bb).ok();
                        val_stack.clear();
                        let dead_bb = self.context.append_basic_block(function, "after_jump");
                        builder.position_at_end(dead_bb);
                    }
                },
                Part::JumpIfTrue(name) => {
                    let cond = if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            val
                        } else {
                            let zero = val.get_type().const_int(0, false);
                            builder.build_int_compare(IntPredicate::NE, val, zero, "tobool").unwrap()
                        }
                    } else if let Some(fval) = val_stack.pop_float() {
                        let zero = fval.get_type().const_float(0.0);
                        builder.build_float_compare(inkwell::FloatPredicate::ONE, fval, zero, "ftobool").unwrap()
                    } else {
                        self.bool_type.const_int(0, false)
                    };
                    if let Some(target_bb) = label_blocks.get(&name) {
                        let fallthrough_bb = self.context.append_basic_block(function, "fallthrough");
                        builder.build_conditional_branch(cond, *target_bb, fallthrough_bb).ok();
                        builder.position_at_end(fallthrough_bb);
                    }
                },
                Part::JumpIfFalse(name) => {
                    let is_true = if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            val
                        } else {
                            let zero = val.get_type().const_int(0, false);
                            builder.build_int_compare(IntPredicate::NE, val, zero, "to_bool").unwrap()
                        }
                    } else if let Some(fval) = val_stack.pop_float() {
                        let zero = fval.get_type().const_float(0.0);
                        builder.build_float_compare(inkwell::FloatPredicate::ONE, fval, zero, "ftobool").unwrap()
                    } else {
                        self.bool_type.const_int(0, false)
                    };
                    if let Some(target_bb) = label_blocks.get(&name) {
                        let fallthrough_bb = self.context.append_basic_block(function, "fallthrough");
                        builder.build_conditional_branch(is_true, fallthrough_bb, *target_bb).ok();
                        builder.position_at_end(fallthrough_bb);
                    }
                }
                Part::Try(name) => {
                    try_targets.push(name);
                }
                Part::EndTry => {
                    try_targets.pop();
                }
                Part::Throw => {
                    if let Some(target) = try_targets.last() {
                        if let Some(target_bb) = label_blocks.get(target) {
                            builder.build_unconditional_branch(*target_bb).ok();
                            let dead_bb = self.context.append_basic_block(function, "after_throw");
                            builder.position_at_end(dead_bb);
                        }
                    }
                }
                Part::TableSwitch { default, cases } => {
                    if let Some(val) = val_stack.pop_int() {
                        let val_i64 = if val.get_type() == self.i64_type {
                            val
                        } else {
                            builder.build_int_z_extend(val, self.i64_type, "switch_ext").unwrap_or(val)
                        };
                        if let Some(default_bb) = label_blocks.get(&default) {
                            let cases_bbs: Vec<(inkwell::values::IntValue<'ctx>, inkwell::basic_block::BasicBlock<'ctx>)> = cases
                                .iter()
                                .filter_map(|(c_val, target)| {
                                    label_blocks.get(target).map(|bb| (self.i64_type.const_int(*c_val as u64, false), *bb))
                                })
                                .collect();
                            builder.build_switch(val_i64, *default_bb, &cases_bbs).ok();
                            let dead_bb = self.context.append_basic_block(function, "after_switch");
                            builder.position_at_end(dead_bb);
                        }
                    }
                },
                Part::Halt => break,
                Part::BitwiseNot(_) => {
                    if let Some(val) = val_stack.pop_int() {
                        val_stack.push_int(builder.build_not(val, "not_tmp").unwrap());
                    }
                },
                Part::ReturnVoid => {
                    if let Some(current_bb) = builder.get_insert_block() {
                        if current_bb.get_terminator().is_none() {
                            builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
                        }
                    }
                },
                Part::PushLocal(name) => {
                    let alloca = locals_map.entry(name.clone()).or_insert_with(|| {
                        builder.build_alloca(self.i64_type, &name).unwrap()
                    });
                    let loaded = builder.build_load(self.i64_type, *alloca, "loc_load").unwrap().into_int_value();
                    if !name.starts_with("__") && local_is_float.get(&name) == Some(&true) {
                        let fval = builder.build_bit_cast(loaded, self.f64_type, "loc_load_f").unwrap().into_float_value();
                        val_stack.push_float(fval);
                    } else if !name.starts_with("__") && local_is_bool.get(&name) == Some(&true) {
                        let bval = builder.build_int_truncate(loaded, self.bool_type, "loc_load_b").unwrap();
                        val_stack.push_int(bval);
                    } else {
                        val_stack.push_int(loaded);
                    }
                },
                Part::StoreLocal(name) => {
                    let alloca = locals_map.entry(name.clone()).or_insert_with(|| {
                        builder.build_alloca(self.i64_type, "loc").unwrap()
                    });
                    if let Some(fval) = val_stack.pop_float() {
                        let is_flt = !name.starts_with("__");
                        local_is_float.insert(name.clone(), is_flt);
                        local_is_bool.insert(name.clone(), false);
                        let val_f64 = if fval.get_type() == self.f64_type {
                            fval
                        } else {
                            builder.build_float_ext(fval, self.f64_type, "loc_ext_f").unwrap()
                        };
                        let bitcast = builder.build_bit_cast(val_f64, self.i64_type, "f_to_i").unwrap().into_int_value();
                        builder.build_store(*alloca, bitcast).unwrap();
                    } else if let Some(ival) = val_stack.pop_int() {
                        local_is_float.insert(name.clone(), false);
                        let (val_i64, is_bool) = if ival.get_type() == self.bool_type {
                            (builder.build_int_z_extend(ival, self.i64_type, "loc_ext_b").unwrap(), !name.starts_with("__"))
                        } else if ival.get_type() == self.i64_type {
                            (ival, false)
                        } else {
                            (builder.build_int_s_extend(ival, self.i64_type, "loc_ext").unwrap(), false)
                        };
                        local_is_bool.insert(name.clone(), is_bool);
                        builder.build_store(*alloca, val_i64).unwrap();
                    }
                },
                Part::AllocStackStruct(_name) | Part::AllocStruct(_name) => {
                    let alloca = builder.build_alloca(self.i64_type, "struct_alloc").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "ptr_int").unwrap();
                    val_stack.push_int(ptr_int);
                },
                Part::GetStructField { offset, size, .. } => {
                    let base = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let base_ptr = builder.build_int_to_ptr(base, self.context.ptr_type(AddressSpace::from(0)), "base_ptr").unwrap();
                    let offset_val = self.i64_type.const_int(offset as u64, false);
                    let field_ptr = unsafe { builder.build_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
                    let ty = match size {
                        Size::S8 => self.i8_type,
                        Size::S16 => self.i16_type,
                        Size::S32 => self.i32_type,
                        _ => self.i64_type,
                    };
                    let loaded = builder.build_load(ty, field_ptr, "fld").unwrap();
                    if let Some(inst) = loaded.as_instruction_value() {
                        let _ = inst.set_metadata(alias_scope_list, alias_scope_kind);
                    }
                    val_stack.push_int(loaded.into_int_value());
                },
                Part::SetStructField { offset, .. } => {
                    if let Some(val) = val_stack.pop_int() {
                        if let Some(base) = val_stack.ints.last().cloned() {
                            let base_ptr = builder.build_int_to_ptr(base, self.context.ptr_type(AddressSpace::from(0)), "base_ptr").unwrap();
                            let offset_val = self.i64_type.const_int(offset as u64, false);
                            let field_ptr = unsafe { builder.build_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
                            if let Ok(store_inst) = builder.build_store(field_ptr, val) {
                                let _ = store_inst.set_metadata(alias_scope_list, alias_scope_kind);
                            }
                        }
                    }
                },
                Part::GetStructFieldPtr { offset, .. } => {
                    if let Some(base) = val_stack.pop_int() {
                        let offset_val = self.i64_type.const_int(offset as u64, false);
                        val_stack.push_int(builder.build_int_add(base, offset_val, "ptr_add").unwrap());
                    }
                },
                Part::UnaryMath(_size, math_type) => {
                    match math_type {
                        UnaryMathType::Abs => {
                            if let Some(val) = val_stack.pop_int() {
                                let zero = val.get_type().const_int(0, false);
                                let neg = builder.build_int_neg(val, "neg").unwrap();
                                let is_neg = builder.build_int_compare(IntPredicate::SLT, val, zero, "is_neg").unwrap();
                                let abs = builder.build_select(is_neg, neg, val, "abs").unwrap();
                                val_stack.push_int(abs.into_int_value());
                            }
                        },
                        UnaryMathType::Negate => {
                            if let Some(val) = val_stack.pop_int() {
                                val_stack.push_int(builder.build_int_neg(val, "neg").unwrap());
                            }
                        },
                        UnaryMathType::Increment => {
                            if let Some(val) = val_stack.pop_int() {
                                let one = val.get_type().const_int(1, false);
                                val_stack.push_int(builder.build_int_add(val, one, "inc").unwrap());
                            }
                        },
                        UnaryMathType::Decrement => {
                            if let Some(val) = val_stack.pop_int() {
                                let one = val.get_type().const_int(1, false);
                                val_stack.push_int(builder.build_int_sub(val, one, "dec").unwrap());
                            }
                        },
                        _ => {}
                    }
                },
                Part::FusedMultiplyAdd(_) => {
                    if val_stack.floats.len() >= 3 {
                        let c = val_stack.pop_float().unwrap();
                        let b = val_stack.pop_float().unwrap();
                        let a = val_stack.pop_float().unwrap();
                        let is_f64 = a.get_type() == self.f64_type;
                        let intrinsic_name = if is_f64 { "llvm.fma.f64" } else { "llvm.fma.f32" };
                        let f_type = if is_f64 { self.f64_type } else { self.f32_type };
                        let fma_fn = self.module.get_function(intrinsic_name)
                            .unwrap_or_else(|| self.module.add_function(
                                intrinsic_name,
                                f_type.fn_type(&[f_type.into(), f_type.into(), f_type.into()], false),
                                None,
                            ));
                        let res = builder.build_call(fma_fn, &[a.into(), b.into(), c.into()], "fma").unwrap();
                        if let inkwell::values::ValueKind::Basic(val) = res.try_as_basic_value() {
                            let fv = val.into_float_value();
                            if let Some(inst) = fv.as_instruction() {
                                let _ = inst.set_fast_math_flags(inkwell::values::FastMathFlags::all());
                            }
                            val_stack.push_float(fv);
                        }
                    }
                },
                Part::MemCopy { size } => {
                    if val_stack.ints.len() >= 2 {
                        let src_val = val_stack.pop_int().unwrap();
                        let dest_val = val_stack.pop_int().unwrap();
                        let dest_ptr = builder.build_int_to_ptr(dest_val, ptr_type, "dst_ptr").unwrap();
                        let src_ptr = builder.build_int_to_ptr(src_val, ptr_type, "src_ptr").unwrap();
                        let size_val = self.i64_type.const_int(size as u64, false);
                        let _ = builder.build_memcpy(dest_ptr, 8, src_ptr, 8, size_val);
                    }
                },
                Part::MemSet { value, size } => {
                    if let Some(dest_val) = val_stack.pop_int() {
                        let dest_ptr = builder.build_int_to_ptr(dest_val, ptr_type, "dst_ptr").unwrap();
                        let val_u8 = self.i8_type.const_int(value as u64, false);
                        let size_val = self.i64_type.const_int(size as u64, false);
                        let _ = builder.build_memset(dest_ptr, 8, val_u8, size_val);
                    }
                },
                Part::Bitcast(_from_sz, to_sz) => {
                    if let Some(fval) = val_stack.pop_float() {
                        let to_ty = match to_sz {
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let ival = builder.build_bit_cast(fval, to_ty, "f2i_cast").unwrap().into_int_value();
                        val_stack.push_int(ival);
                    } else if let Some(ival) = val_stack.pop_int() {
                        let to_ty = match to_sz {
                            Size::S32 => self.f32_type,
                            _ => self.f64_type,
                        };
                        let fval = builder.build_bit_cast(ival, to_ty, "i2f_cast").unwrap().into_float_value();
                        val_stack.push_float(fval);
                    }
                },
                Part::DataStackAlloc { size, .. } => {
                    let array_ty = self.i8_type.array_type(size as u32);
                    let alloca = builder.build_alloca(array_ty, "ds_alloc").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "ds_ptr").unwrap();
                    val_stack.push_int(ptr_int);
                },
                Part::DataStackPush { .. } => {},
                Part::DataStackPop { .. } => {},
                Part::BufferAppend { size, .. } => {
                    if let Some(val) = val_stack.pop_int() {
                        if let Some(buf_ptr_int) = val_stack.ints.last().cloned() {
                            let buf_ptr = builder.build_int_to_ptr(buf_ptr_int, ptr_type, "buf_ptr").unwrap();
                            let ty = match size {
                                Size::S8 => self.i8_type,
                                Size::S16 => self.i16_type,
                                Size::S32 => self.i32_type,
                                _ => self.i64_type,
                            };
                            let val_typed = if val.get_type() == ty {
                                val
                            } else {
                                builder.build_int_truncate(val, ty, "trunc_buf").unwrap_or(val)
                            };
                            builder.build_store(buf_ptr, val_typed).ok();
                        }
                    }
                },
                Part::BufferGet { size } => {
                    if val_stack.ints.len() >= 2 {
                        let idx = val_stack.pop_int().unwrap();
                        let base_int = val_stack.pop_int().unwrap();
                        let base_ptr = builder.build_int_to_ptr(base_int, ptr_type, "base_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let elem_ptr = unsafe { builder.build_gep(ty, base_ptr, &[idx], "buf_gep").unwrap() };
                        let loaded = builder.build_load(ty, elem_ptr, "buf_elem").unwrap();
                        val_stack.push_int(loaded.into_int_value());
                    }
                },
                Part::BufferSet { size } => {
                    if val_stack.ints.len() >= 3 {
                        let val = val_stack.pop_int().unwrap();
                        let idx = val_stack.pop_int().unwrap();
                        let base_int = val_stack.pop_int().unwrap();
                        let base_ptr = builder.build_int_to_ptr(base_int, ptr_type, "base_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let elem_ptr = unsafe { builder.build_gep(ty, base_ptr, &[idx], "buf_gep").unwrap() };
                        builder.build_store(elem_ptr, val).ok();
                    }
                },
                Part::BufferLen { .. } => {
                    val_stack.push_int(self.i64_type.const_int(0, false));
                }
                Part::AllocRaw { size, .. } => {
                    let array_ty = self.i8_type.array_type(size as u32);
                    let alloca = builder.build_alloca(array_ty, "alloc_raw").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "alloc_raw_ptr").unwrap();
                    val_stack.push_int(ptr_int);
                }
                Part::FreeRaw => {}
                Part::LoadPtr(size) => {
                    if let Some(addr_int) = val_stack.pop_int() {
                        let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "load_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let loaded = builder.build_load(ty, ptr, "loaded_val").unwrap().into_int_value();
                        let ext = if ty == self.i64_type {
                            loaded
                        } else {
                            builder.build_int_z_extend(loaded, self.i64_type, "loaded_ext").unwrap_or(loaded)
                        };
                        val_stack.push_int(ext);
                    }
                }
                Part::StorePtr(size) => {
                    if val_stack.ints.len() >= 2 {
                        let val = val_stack.pop_int().unwrap();
                        let addr_int = val_stack.pop_int().unwrap();
                        let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "store_ptr").unwrap();
                        let ty = match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        };
                        let val_typed = if val.get_type() == ty {
                            val
                        } else if val.get_type().get_bit_width() < ty.get_bit_width() {
                            builder.build_int_z_extend(val, ty, "store_zext").unwrap_or(val)
                        } else {
                            builder.build_int_truncate(val, ty, "store_trunc").unwrap_or(val)
                        };
                        builder.build_store(ptr, val_typed).ok();
                    }
                },
                Part::VectorLoad { size, lanes } => {
                    if let Some(addr_int) = val_stack.pop_int() {
                        let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "vec_ptr").unwrap();
                        let is_float = size == Size::S32 || size == Size::S64;
                        if is_float {
                            let elem_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                            let vec_ty = elem_ty.vec_type(lanes as u32);
                            if let Ok(loaded) = builder.build_load(vec_ty, ptr, "v_load") {
                                vector_values.push(loaded.into_vector_value());
                            }
                        } else {
                            let elem_ty = match size {
                                Size::S8 => self.i8_type,
                                Size::S16 => self.i16_type,
                                Size::S32 => self.i32_type,
                                _ => self.i64_type,
                            };
                            let vec_ty = elem_ty.vec_type(lanes as u32);
                            if let Ok(loaded) = builder.build_load(vec_ty, ptr, "v_load") {
                                vector_values.push(loaded.into_vector_value());
                            }
                        }
                    }
                },
                Part::VectorStore { .. } => {
                    if let Some(vec_val) = vector_values.pop() {
                        if let Some(addr_int) = val_stack.pop_int() {
                            let ptr = builder.build_int_to_ptr(addr_int, ptr_type, "vec_ptr").unwrap();
                            builder.build_store(ptr, vec_val).ok();
                        }
                    }
                },
                Part::VectorOp { size, lanes, op } => {
                    let is_float = size == Size::S32 || size == Size::S64;
                    if op == crate::builder::part::VectorOpType::Fma {
                        if vector_values.len() >= 3 {
                            let c = vector_values.pop().unwrap();
                            let b = vector_values.pop().unwrap();
                            let a = vector_values.pop().unwrap();
                            let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                            let vec_ty = f_ty.vec_type(lanes as u32);
                            let intrinsic = if size == Size::S64 {
                                format!("llvm.fma.v{}f64", lanes)
                            } else {
                                format!("llvm.fma.v{}f32", lanes)
                            };
                            let fma_fn = self.module.get_function(&intrinsic)
                                .unwrap_or_else(|| self.module.add_function(
                                    &intrinsic,
                                    vec_ty.fn_type(&[vec_ty.into(), vec_ty.into(), vec_ty.into()], false),
                                    None,
                                ));
                            let res = builder.build_call(fma_fn, &[a.into(), b.into(), c.into()], "vec_fma").unwrap();
                            if let inkwell::values::ValueKind::Basic(val) = res.try_as_basic_value() {
                                vector_values.push(val.into_vector_value());
                            }
                        }
                    } else if vector_values.len() >= 2 {
                        let rhs = vector_values.pop().unwrap();
                        let lhs = vector_values.pop().unwrap();
                        if is_float {
                            let res = match op {
                                crate::builder::part::VectorOpType::Add => builder.build_float_add(lhs, rhs, "v_add").ok(),
                                crate::builder::part::VectorOpType::Sub => builder.build_float_sub(lhs, rhs, "v_sub").ok(),
                                crate::builder::part::VectorOpType::Mul => builder.build_float_mul(lhs, rhs, "v_mul").ok(),
                                crate::builder::part::VectorOpType::Div => builder.build_float_div(lhs, rhs, "v_div").ok(),
                                crate::builder::part::VectorOpType::Min => {
                                    let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                                    let vec_ty = f_ty.vec_type(lanes as u32);
                                    let intrinsic = if size == Size::S64 { format!("llvm.minnum.v{}f64", lanes) } else { format!("llvm.minnum.v{}f32", lanes) };
                                    let min_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(min_fn, &[lhs.into(), rhs.into()], "v_min").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Max => {
                                    let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                                    let vec_ty = f_ty.vec_type(lanes as u32);
                                    let intrinsic = if size == Size::S64 { format!("llvm.maxnum.v{}f64", lanes) } else { format!("llvm.maxnum.v{}f32", lanes) };
                                    let max_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(max_fn, &[lhs.into(), rhs.into()], "v_max").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Dot => {
                                    let mul = builder.build_float_mul(lhs, rhs, "v_dot_mul").ok()?;
                                    let f_ty = if size == Size::S64 { self.f64_type } else { self.f32_type };
                                    let vec_ty = f_ty.vec_type(lanes as u32);
                                    let mut sum = builder.build_extract_element(mul, self.i32_type.const_int(0, false), "d0").ok()?.into_float_value();
                                    for l in 1..lanes {
                                        let elem = builder.build_extract_element(mul, self.i32_type.const_int(l as u64, false), &format!("d{}", l)).ok()?.into_float_value();
                                        sum = builder.build_float_add(sum, elem, "dsum").ok()?;
                                    }
                                    let mut vec_res = vec_ty.get_undef();
                                    for l in 0..lanes {
                                        vec_res = builder.build_insert_element(vec_res, sum, self.i32_type.const_int(l as u64, false), &format!("v_ins{}", l)).ok()?;
                                    }
                                    Some(vec_res)
                                },
                                _ => builder.build_float_add(lhs, rhs, "v_add").ok(),
                            };
                            if let Some(r) = res {
                                vector_values.push(r);
                            }
                        } else {
                            let elem_ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                            let vec_ty = elem_ty.vec_type(lanes as u32);
                            let res = match op {
                                crate::builder::part::VectorOpType::Add => builder.build_int_add(lhs, rhs, "v_iadd").ok(),
                                crate::builder::part::VectorOpType::Sub => builder.build_int_sub(lhs, rhs, "v_isub").ok(),
                                crate::builder::part::VectorOpType::Mul => builder.build_int_mul(lhs, rhs, "v_imul").ok(),
                                crate::builder::part::VectorOpType::Div => builder.build_int_signed_div(lhs, rhs, "v_idiv").ok(),
                                crate::builder::part::VectorOpType::Min => {
                                    let intrinsic = match size { Size::S8 => format!("llvm.smin.v{}i8", lanes), Size::S16 => format!("llvm.smin.v{}i16", lanes), Size::S32 => format!("llvm.smin.v{}i32", lanes), _ => format!("llvm.smin.v{}i64", lanes) };
                                    let min_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(min_fn, &[lhs.into(), rhs.into()], "v_imin").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Max => {
                                    let intrinsic = match size { Size::S8 => format!("llvm.smax.v{}i8", lanes), Size::S16 => format!("llvm.smax.v{}i16", lanes), Size::S32 => format!("llvm.smax.v{}i32", lanes), _ => format!("llvm.smax.v{}i64", lanes) };
                                    let max_fn = self.module.get_function(&intrinsic).unwrap_or_else(|| self.module.add_function(&intrinsic, vec_ty.fn_type(&[vec_ty.into(), vec_ty.into()], false), None));
                                    builder.build_call(max_fn, &[lhs.into(), rhs.into()], "v_imax").ok().and_then(|c| match c.try_as_basic_value() {
                                        inkwell::values::ValueKind::Basic(v) => Some(v.into_vector_value()),
                                        _ => None,
                                    })
                                },
                                crate::builder::part::VectorOpType::Dot => {
                                    let mul = builder.build_int_mul(lhs, rhs, "v_idot_mul").ok()?;
                                    let mut sum = builder.build_extract_element(mul, self.i32_type.const_int(0, false), "id0").ok()?.into_int_value();
                                    for l in 1..lanes {
                                        let elem = builder.build_extract_element(mul, self.i32_type.const_int(l as u64, false), &format!("id{}", l)).ok()?.into_int_value();
                                        sum = builder.build_int_add(sum, elem, "idsum").ok()?;
                                    }
                                    let mut vec_res = vec_ty.get_undef();
                                    for l in 0..lanes {
                                        vec_res = builder.build_insert_element(vec_res, sum, self.i32_type.const_int(l as u64, false), &format!("v_iins{}", l)).ok()?;
                                    }
                                    Some(vec_res)
                                },
                                _ => builder.build_int_add(lhs, rhs, "v_iadd").ok(),
                            };
                            if let Some(r) = res {
                                vector_values.push(r);
                            }
                        }
                    }
                },
                Part::WorkgroupBarrier => {
                    builder.build_fence(inkwell::AtomicOrdering::AcquireRelease, false, "fence").ok();
                },
                Part::AllocSharedMemory { size, .. } | Part::DeviceHeapAlloc { bytes: size } => {
                    let array_ty = self.i8_type.array_type(size as u32);
                    let alloca = builder.build_alloca(array_ty, "shared_mem").unwrap();
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "shared_ptr").unwrap();
                    val_stack.push_int(ptr_int);
                },
                Part::Call(name, args) | Part::CallStd { name, args } => {
                    let func_opt = self.get_or_declare_std_function(&name)
                        .or_else(|| self.module.get_function(&name));
                    if let Some(fn_val) = func_opt {
                        let fn_type = fn_val.get_type();
                        let param_types = fn_type.get_param_types();
                        let mut call_args: Vec<inkwell::values::BasicMetadataValueEnum<'ctx>> = Vec::new();
                        if args.is_empty() {
                            let mut popped = Vec::new();
                            for ty in param_types.iter().rev() {
                                let is_flt = val_stack.pop_is_float();
                                if ty.is_float_type() {
                                    let f_opt = match is_flt {
                                        Some(true) => val_stack.floats.pop(),
                                        Some(false) => val_stack.ints.pop().map(|iv| {
                                            let iv64 = if iv.get_type().get_bit_width() < 64 {
                                                builder.build_int_s_extend(iv, self.i64_type, "i2f_sext").unwrap()
                                            } else {
                                                iv
                                            };
                                            builder.build_bit_cast(iv64, self.f64_type, "i2f_bc").unwrap().into_float_value()
                                        }),
                                        None => None,
                                    };
                                    if let Some(f) = f_opt {
                                        let f_cast = if f.get_type() == ty.into_float_type() {
                                            f
                                        } else if ty.into_float_type() == self.f64_type {
                                            builder.build_float_ext(f, self.f64_type, "fext").unwrap()
                                        } else {
                                            builder.build_float_trunc(f, self.f32_type, "ftrunc").unwrap()
                                        };
                                        popped.push(f_cast.into());
                                    } else {
                                        popped.push(ty.into_float_type().const_float(0.0).into());
                                    }
                                } else if ty.is_int_type() {
                                    let iv_opt = match is_flt {
                                        Some(false) => val_stack.ints.pop(),
                                        Some(true) => val_stack.floats.pop().map(|f| {
                                            let f64_v = if f.get_type() == self.f64_type {
                                                f
                                            } else {
                                                builder.build_float_ext(f, self.f64_type, "f2i_ext").unwrap()
                                            };
                                            builder.build_bit_cast(f64_v, self.i64_type, "f2i_bc").unwrap().into_int_value()
                                        }),
                                        None => None,
                                    };
                                    if let Some(iv) = iv_opt {
                                        let target_ity = ty.into_int_type();
                                        let iv_cast = if iv.get_type() == target_ity {
                                            iv
                                        } else if iv.get_type().get_bit_width() == 1 {
                                            builder.build_int_z_extend(iv, target_ity, "zext").unwrap()
                                        } else if iv.get_type().get_bit_width() < target_ity.get_bit_width() {
                                            builder.build_int_s_extend(iv, target_ity, "sext").unwrap()
                                        } else {
                                            builder.build_int_truncate(iv, target_ity, "itrunc").unwrap()
                                        };
                                        popped.push(iv_cast.into());
                                    } else {
                                        popped.push(ty.into_int_type().const_int(0, false).into());
                                    }
                                } else if ty.is_pointer_type() {
                                    let iv_opt = match is_flt {
                                        Some(false) => val_stack.ints.pop(),
                                        _ => None,
                                    };
                                    if let Some(iv) = iv_opt {
                                        let p = builder.build_int_to_ptr(iv, ptr_type, "i2p").unwrap();
                                        popped.push(p.into());
                                    } else {
                                        popped.push(ptr_type.const_null().into());
                                    }
                                }
                            }
                            popped.reverse();
                            call_args = popped;
                        } else {
                            for arg in args {
                                match arg {
                                    Part::Integer(sz, val, is_s) => {
                                        let it = match sz {
                                            Size::S8 => self.i8_type,
                                            Size::S16 => self.i16_type,
                                            Size::S32 => self.i32_type,
                                            Size::S128 => self.i128_type,
                                            _ => self.i64_type,
                                        };
                                        call_args.push(it.const_int(val, is_s).into());
                                    }
                                    Part::Decimal(sz, val) => {
                                        let ft = if sz == Size::S32 { self.f32_type } else { self.f64_type };
                                        call_args.push(ft.const_float(val).into());
                                    }
                                    Part::PushLocal(loc_name) => {
                                        if let Some(loc_ptr) = locals_map.get(&loc_name) {
                                            let is_flt = local_is_float.get(&loc_name).copied().unwrap_or(false);
                                            if is_flt {
                                                let ld = builder.build_load(self.f64_type, *loc_ptr, "arg_ld_f").unwrap();
                                                call_args.push(ld.into());
                                            } else {
                                                let ld = builder.build_load(self.i64_type, *loc_ptr, "arg_ld_i").unwrap();
                                                call_args.push(ld.into());
                                            }
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }

                        let call_res = builder.build_call(fn_val, &call_args, "call_out").unwrap();
                        match call_res.try_as_basic_value() {
                            inkwell::values::ValueKind::Basic(val) => {
                                if val.is_float_value() {
                                    val_stack.push_float(val.into_float_value());
                                } else if val.is_int_value() {
                                    val_stack.push_int(val.into_int_value());
                                } else if val.is_pointer_value() {
                                    let p_int = builder.build_ptr_to_int(val.into_pointer_value(), self.i64_type, "p2i").unwrap();
                                    val_stack.push_int(p_int);
                                }
                            }
                            _ => {}
                        }
                    }
                },
                _ => {}
            }
        }

        if let Some(current_bb) = builder.get_insert_block() {
            if current_bb.get_terminator().is_none() {
                builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
            }
        }

        self.optimize_pure_function(function);

        Some(function)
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

    pub fn ivm_compile(
        &self,
        paper: Paper,
    ) -> Option<Chunk> {
        let mut chunk = Chunk::new();
        let mut local_slots: std::collections::HashMap<String, u8> = std::collections::HashMap::new();
        local_slots.insert("global_id".to_string(), 0);
        local_slots.insert("thread_idx".to_string(), 1);
        local_slots.insert("block_idx".to_string(), 2);
        let mut next_slot: u8 = 3;
        let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut jumps_to_patch: Vec<(usize, String, bool)> = Vec::new();

        for part in paper.parts {
            match part {
                Part::Print => {
                    chunk.write(OpCode::PrintTopOfStack);
                },
                Part::String(s) => {
                    let const_idx = chunk.add_constant(Value::Str(std::rc::Rc::new(s)));
                    chunk.write(OpCode::PushConstant8);
                    chunk.write(const_idx);
                },
                Part::Integer(size, value, _unsigned) => {
                    match size {
                        Size::S8 => {
                            chunk.write(OpCode::LoadImmediateI8);
                            chunk.write(value as u8);
                        },
                        Size::S16 => {
                            chunk.write(OpCode::LoadImmediateI16);
                            chunk.write(value as u16);
                        },
                        Size::S32 => {
                            chunk.write(OpCode::LoadImmediateI32);
                            chunk.write(value as i32);
                        },
                        Size::S64 => {
                            chunk.write(OpCode::LoadImmediateI64);
                            chunk.write(value as i64);
                        },
                        Size::S128 => {

                        }
                    }
                },
                Part::CalculateInteger(size, mode) => {
                    match size {
                        Size::S8 => match mode {
                            IntegerCalculateType::Add => chunk.write(OpCode::AddInt8),
                            IntegerCalculateType::Sub => chunk.write(OpCode::SubtractInt8),
                            IntegerCalculateType::Mul => chunk.write(OpCode::MultiplyInt8),
                            IntegerCalculateType::Div(_) => chunk.write(OpCode::DivideInt8),
                            IntegerCalculateType::Rem(_) => chunk.write(OpCode::ModuloInt32),
                        },
                        Size::S16 => match mode {
                            IntegerCalculateType::Add => chunk.write(OpCode::AddInt16),
                            IntegerCalculateType::Sub => chunk.write(OpCode::SubtractInt16),
                            IntegerCalculateType::Mul => chunk.write(OpCode::MultiplyInt16),
                            IntegerCalculateType::Div(_) => chunk.write(OpCode::DivideInt16),
                            IntegerCalculateType::Rem(_) => chunk.write(OpCode::ModuloInt32),
                        },
                        Size::S32 => match mode {
                            IntegerCalculateType::Add => chunk.write(OpCode::AddInt32),
                            IntegerCalculateType::Sub => chunk.write(OpCode::SubtractInt32),
                            IntegerCalculateType::Mul => chunk.write(OpCode::MultiplyInt32),
                            IntegerCalculateType::Div(unsigned) => {
                                chunk.write(if unsigned { OpCode::DivideUnsigned32 } else { OpCode::DivideInt32 });
                            }
                            IntegerCalculateType::Rem(_) => chunk.write(OpCode::ModuloInt32),
                        },
                        Size::S64 => match mode {
                            IntegerCalculateType::Add => chunk.write(OpCode::AddInt64),
                            IntegerCalculateType::Sub => chunk.write(OpCode::SubtractInt64),
                            IntegerCalculateType::Mul => chunk.write(OpCode::MultiplyInt64),
                            IntegerCalculateType::Div(unsigned) => {
                                chunk.write(if unsigned { OpCode::DivideUnsigned64 } else { OpCode::DivideInt64 });
                            }
                            IntegerCalculateType::Rem(_) => chunk.write(OpCode::ModuloInt64),
                        },
                        Size::S128 => {}
                    }
                },
                Part::ComparisonInteger(mode, _unsigned, size) => {
                    match mode {
                        IntegerComparisonType::Equal => {
                            chunk.write(if size {OpCode::EqualInt64} else {OpCode::EqualInt32})
                        },
                        IntegerComparisonType::NotEqual => {
                            chunk.write(if size {OpCode::NotEqualInt64} else {OpCode::NotEqualInt32})
                        },
                        IntegerComparisonType::Greater => {
                            chunk.write(if size {OpCode::GreaterThanInt64} else {OpCode::GreaterThanInt32})
                        },
                        IntegerComparisonType::GreaterEqual => {
                            chunk.write(if size {OpCode::GreaterOrEqualInt64} else {OpCode::GreaterOrEqualInt32})
                        },
                        IntegerComparisonType::Less => {
                            chunk.write(if size {OpCode::LessThanInt64} else {OpCode::LessThanInt32})
                        },
                        IntegerComparisonType::LessEqual => {
                            chunk.write(if size {OpCode::LessOrEqualInt64} else {OpCode::LessOrEqualInt32})
                        }
                    }
                },
                Part::ResizeInteger(_current_size, _to_size, _z_or_s) => {

                },
                Part::ReturnInteger => {
                    chunk.write(OpCode::ReturnFromFunction);
                },
                Part::Decimal(size, value) => {
                    match size {
                        Size::S32 => {
                            chunk.write(OpCode::LoadImmediateF32);
                            chunk.write(value as f32);
                        }
                        Size::S64 => {
                            chunk.write(OpCode::LoadImmediateF64);
                            chunk.write(value);
                        }
                        _ => {}
                    }
                }
                Part::CalculateDecimal(size, mode) => {
                    match size {
                        Size::S32 => {
                            match mode {
                                DecimalCalculateType::Add => {
                                    chunk.write(OpCode::AddFloat32);
                                },
                                DecimalCalculateType::Sub => {
                                    chunk.write(OpCode::SubtractFloat32);
                                },
                                DecimalCalculateType::Mul => {
                                    chunk.write(OpCode::MultiplyFloat32);
                                },
                                DecimalCalculateType::Div => {
                                    chunk.write(OpCode::DivideFloat32);
                                },
                                DecimalCalculateType::Rem => {
                                    chunk.write(OpCode::ModuloFloat32);
                                }
                            }
                        }
                        Size::S64 => {
                            match mode {
                                DecimalCalculateType::Add => {
                                    chunk.write(OpCode::AddFloat64);
                                },
                                DecimalCalculateType::Sub => {
                                    chunk.write(OpCode::SubtractFloat64);
                                },
                                DecimalCalculateType::Mul => {
                                    chunk.write(OpCode::MultiplyFloat64);
                                },
                                DecimalCalculateType::Div => {
                                    chunk.write(OpCode::DivideFloat64);
                                },
                                DecimalCalculateType::Rem => {
                                    chunk.write(OpCode::ModuloFloat64);
                                }
                            }
                        }
                        _ => {}
                    }
                },
                Part::Pop => chunk.write(OpCode::PopStack),
                Part::Dup => chunk.write(OpCode::DuplicateTop),
                Part::Swap => chunk.write(OpCode::SwapTopTwo),
                Part::RotateThree => chunk.write(OpCode::RotateTopThree),
                Part::PushNull => chunk.write(OpCode::PushNull),
                Part::Bool(b) => chunk.write(if b { OpCode::PushTrue } else { OpCode::PushFalse }),
                Part::Nop => chunk.write(OpCode::NoOperation),
                Part::Halt => chunk.write(OpCode::Halt),
                Part::ReturnVoid => chunk.write(OpCode::ReturnFromFunction),
                Part::GetArrayLength => chunk.write(OpCode::GetArrayLength),
                Part::GetArrayElement => chunk.write(OpCode::GetArrayIndexInt32),
                Part::SetArrayElement => chunk.write(OpCode::SetArrayIndexInt32),
                Part::ResizeArray => chunk.write(OpCode::ResizeArray),
                Part::MapContainsKey => chunk.write(OpCode::MapContainsKey),
                Part::MapRemoveKey => chunk.write(OpCode::MapRemoveKey),
                Part::MapGetOrDefault => chunk.write(OpCode::MapGetOrDefaultValue),
                Part::AllocateSlice => chunk.write(OpCode::NoOperation),
                Part::EnterMonitor => chunk.write(OpCode::EnterMonitor),
                Part::ExitMonitor => chunk.write(OpCode::ExitMonitor),
                Part::YieldThread => chunk.write(OpCode::YieldCurrentThread),
                Part::Throw => chunk.write(OpCode::ThrowException),
                Part::EndTry => chunk.write(OpCode::EndTryBlock),
                Part::UnaryMath(size, UnaryMathType::Abs) => match size {
                    Size::S32 => chunk.write(OpCode::AbsoluteInt32),
                    Size::S64 => chunk.write(OpCode::AbsoluteInt64),
                    _ => {}
                },
                Part::UnaryMath(size, UnaryMathType::Sqrt) => match size {
                    Size::S32 => chunk.write(OpCode::SquareRootFloat32),
                    Size::S64 => chunk.write(OpCode::SquareRootFloat64),
                    _ => {}
                },
                Part::UnaryMath(_size, UnaryMathType::Floor) => chunk.write(OpCode::FloorFloat32),
                Part::UnaryMath(_size, UnaryMathType::Ceil) => chunk.write(OpCode::CeilFloat32),
                Part::UnaryMath(_size, UnaryMathType::Round) => chunk.write(OpCode::RoundFloat32),
                Part::UnaryMath(_size, UnaryMathType::Truncate) => chunk.write(OpCode::TruncateFloat32),
                Part::UnaryMath(size, UnaryMathType::Increment) => match size {
                    Size::S32 => chunk.write(OpCode::IncrementInt32),
                    Size::S64 => chunk.write(OpCode::IncrementInt64),
                    _ => {}
                },
                Part::UnaryMath(size, UnaryMathType::Decrement) => match size {
                    Size::S32 => chunk.write(OpCode::DecrementInt32),
                    Size::S64 => chunk.write(OpCode::DecrementInt64),
                    _ => {}
                },
                Part::UnaryMath(size, UnaryMathType::Negate) => match size {
                    Size::S32 => chunk.write(OpCode::NegateInt32),
                    Size::S64 => chunk.write(OpCode::NegateInt64),
                    _ => {}
                },
                Part::FusedMultiplyAdd(size) => match size {
                    Size::S32 => chunk.write(OpCode::FusedMultiplyAddFloat32),
                    Size::S64 => chunk.write(OpCode::FusedMultiplyAddFloat64),
                    _ => {}
                },
                Part::AtomicAdd(_) => chunk.write(OpCode::AtomicAddInt32),
                Part::AtomicSub(_) => chunk.write(OpCode::AtomicSubtractInt32),
                Part::AtomicCas(_) => chunk.write(OpCode::AtomicCompareAndSwapInt32),
                Part::SpawnDetached(name) => {
                    chunk.write(OpCode::SpawnDetached);
                    let const_idx = chunk.add_constant(Value::Str(std::rc::Rc::new(name)));
                    chunk.write(const_idx as u16);
                }
                Part::AllocStackStruct(_) => {
                    chunk.write(OpCode::AllocStackStruct);
                    chunk.write(64u16);
                }
                Part::AllocStruct(_) => {
                    chunk.write(OpCode::AllocStruct);
                    chunk.write(64u16);
                }
                Part::GetStructField { offset, size, .. } => {
                    chunk.write(OpCode::GetStructField);
                    chunk.write(offset as u16);
                    chunk.write(size as u8);
                }
                Part::SetStructField { offset, size, .. } => {
                    chunk.write(OpCode::SetStructField);
                    chunk.write(offset as u16);
                    chunk.write(size as u8);
                }
                Part::GetStructFieldPtr { offset, .. } => {
                    chunk.write(OpCode::GetStructFieldPtr);
                    chunk.write(offset as u16);
                }
                Part::CallMethod { .. } => {
                    chunk.write(OpCode::CallMethod);
                    chunk.write(0u16);
                }
                Part::AllocRaw { size, .. } => {
                    chunk.write(OpCode::AllocRaw);
                    chunk.write(size as u16);
                }
                Part::FreeRaw => chunk.write(OpCode::FreeRaw),
                Part::LoadPtr(size) => {
                    chunk.write(OpCode::LoadPtr);
                    chunk.write(size as u8);
                }
                Part::StorePtr(size) => {
                    chunk.write(OpCode::StorePtr);
                    chunk.write(size as u8);
                }
                Part::OffsetPtr(offset) => {
                    chunk.write(OpCode::OffsetPtr);
                    chunk.write(offset as i16);
                }
                Part::KernelLaunch { .. } => {
                    chunk.write(OpCode::KernelLaunch);
                    chunk.write(0u16);
                }
                Part::DeviceMemoryAlloc(_, size) => {
                    chunk.write(OpCode::DeviceMemoryAlloc);
                    chunk.write(size as u16);
                }
                Part::CopyToDevice(_) => {
                    chunk.write(OpCode::CopyToDevice);
                    chunk.write(0u16);
                }
                Part::CopyFromDevice(_) => {
                    chunk.write(OpCode::CopyFromDevice);
                    chunk.write(0u16);
                }
                Part::BitwiseNot(size) => match size {
                    Size::S32 => chunk.write(OpCode::BitwiseNotInt32),
                    _ => chunk.write(OpCode::BitwiseNotInt64),
                },
                Part::Label(name) => {
                    labels.insert(name, chunk.code.len());
                }
                Part::PushLocal(name) => {
                    let slot = *local_slots.entry(name).or_insert_with(|| {
                        let s = next_slot;
                        next_slot += 1;
                        s
                    });
                    chunk.write(OpCode::GetLocalVariable8);
                    chunk.write(slot);
                }
                Part::StoreLocal(name) => {
                    let slot = *local_slots.entry(name).or_insert_with(|| {
                        let s = next_slot;
                        next_slot += 1;
                        s
                    });
                    chunk.write(OpCode::SetLocalVariable8);
                    chunk.write(slot);
                }
                Part::PushGlobal(_) => chunk.write(OpCode::GetGlobalVariable8),
                Part::StoreGlobal(_) => chunk.write(OpCode::SetGlobalVariable8),
                Part::Jump(target) => {
                    if let Some(_target_pos) = labels.get(&target) {
                        chunk.write(OpCode::LoopJump);
                        let patch_pos = chunk.code.len();
                        chunk.write(0u16);
                        jumps_to_patch.push((patch_pos, target, true));
                    } else {
                        chunk.write(OpCode::UnconditionalJump);
                        let patch_pos = chunk.code.len();
                        chunk.write(0u16);
                        jumps_to_patch.push((patch_pos, target, false));
                    }
                }
                Part::JumpIfTrue(target) => {
                    chunk.write(OpCode::JumpIfTrue);
                    let patch_pos = chunk.code.len();
                    chunk.write(0u16);
                    jumps_to_patch.push((patch_pos, target, false));
                }
                Part::JumpIfFalse(target) => {
                    chunk.write(OpCode::JumpIfFalse);
                    let patch_pos = chunk.code.len();
                    chunk.write(0u16);
                    jumps_to_patch.push((patch_pos, target, false));
                }
                Part::JumpIfNull(_) => chunk.write(OpCode::JumpIfNull),
                Part::JumpIfNonNull(_) => chunk.write(OpCode::JumpIfNonNull),
                Part::Call(..) | Part::CallStd { .. } => chunk.write(OpCode::CallFunction),
                Part::TailCall(..) => chunk.write(OpCode::TailCallFunction),
                Part::TableSwitch { .. } => chunk.write(OpCode::TableSwitch),
                Part::CreateArray { .. } => chunk.write(OpCode::CreateNewArray8),
                Part::CreateMap { .. } => chunk.write(OpCode::CreateNewMap8),
                Part::Try(_) => chunk.write(OpCode::BeginTryBlock),
                Part::CallWithCache { .. } => chunk.write(OpCode::CallWithInlineCache),
                Part::GetPropertyWithCache(_) => chunk.write(OpCode::GetPropertyWithInlineCache),
                Part::SetPropertyWithCache(_) => chunk.write(OpCode::SetPropertyWithInlineCache),
                Part::MegamorphicCall { .. } => chunk.write(OpCode::MegamorphicMethodCall),
                Part::MemCopy { .. } => {},
                Part::MemSet { .. } => {},
                Part::Bitcast(..) => {},
                Part::DataStackAlloc { size, .. } => {
                    chunk.write(OpCode::AllocRaw);
                    chunk.write(size as u16);
                },
                Part::DataStackPush { .. } => {},
                Part::DataStackPop { .. } => {},
                Part::BufferAppend { size, .. } => {
                    chunk.write(OpCode::StorePtr);
                    let sz = match size { Size::S8 => 8u8, Size::S16 => 16u8, Size::S32 => 32u8, _ => 64u8 };
                    chunk.write(sz);
                },
                Part::BufferGet { size } => {
                    chunk.write(OpCode::LoadPtr);
                    let sz = match size { Size::S8 => 8u8, Size::S16 => 16u8, Size::S32 => 32u8, _ => 64u8 };
                    chunk.write(sz);
                },
                Part::BufferSet { size } => {
                    chunk.write(OpCode::StorePtr);
                    let sz = match size { Size::S8 => 8u8, Size::S16 => 16u8, Size::S32 => 32u8, _ => 64u8 };
                    chunk.write(sz);
                },
                Part::BufferLen { .. } => {
                    chunk.write(OpCode::LoadImmediateI32);
                    chunk.write(0i32);
                },
                Part::VectorOp { .. } => {},
                Part::VectorLoad { size, .. } => {
                    chunk.write(OpCode::LoadPtr);
                    let sz = match size { Size::S8 => 8u8, Size::S16 => 16u8, Size::S32 => 32u8, _ => 64u8 };
                    chunk.write(sz);
                },
                Part::VectorStore { size, .. } => {
                    chunk.write(OpCode::StorePtr);
                    let sz = match size { Size::S8 => 8u8, Size::S16 => 16u8, Size::S32 => 32u8, _ => 64u8 };
                    chunk.write(sz);
                },
                Part::WorkgroupBarrier => {},
                Part::AllocSharedMemory { size, .. } => {
                    chunk.write(OpCode::AllocRaw);
                    chunk.write(size as u16);
                },
                Part::DeviceHeapAlloc { .. } => chunk.write(OpCode::DeviceMemoryAlloc),
                Part::IntegerToDecimal(_unsigned, to_size) => match to_size {
                    Size::S32 => chunk.write(OpCode::ConvertInt64ToFloat32),
                    _ => chunk.write(OpCode::ConvertInt64ToFloat64),
                },
                Part::DecimalToInteger(_unsigned, to_size) => match to_size {
                    Size::S32 => chunk.write(OpCode::ConvertFloat64ToInt32),
                    _ => chunk.write(OpCode::ConvertFloat64ToInt64),
                },
                _ => {}
            }
        }

        for (patch_pos, target_name, is_backward) in jumps_to_patch {
            if is_backward {
                let target_pos = labels.get(&target_name).copied().unwrap_or(0);
                let offset = (patch_pos + 2).saturating_sub(target_pos) as u16;
                let bytes = offset.to_be_bytes();
                chunk.code[patch_pos] = bytes[0];
                chunk.code[patch_pos + 1] = bytes[1];
            } else {
                let target_pos = labels.get(&target_name).copied().unwrap_or(chunk.code.len());
                let offset = target_pos.saturating_sub(patch_pos + 2) as u16;
                let bytes = offset.to_be_bytes();
                chunk.code[patch_pos] = bytes[0];
                chunk.code[patch_pos + 1] = bytes[1];
            }
        }

        Some(chunk)
    }
}

#[no_mangle]
#[allow(unused)]
pub extern "C" fn iris_print_logic(engine: *mut IrisEngine) {
    unsafe {
        let engine_ref = &mut *engine;

        if !engine_ref.stack.is_empty() {
            let value = engine_ref.stack.pop().unwrap();
            match value {
                Value::Str(ref s) => println!("{}", s),
                Value::I32(v) => println!("{}", v),
                Value::I64(v) => println!("{}", v),
                Value::F32(v) => {
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    crate::iris_std::__iris_std_io_println_dec(v as f64);
                }
                Value::F64(v) => {
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    crate::iris_std::__iris_std_io_println_dec(v);
                }
                Value::Bool(b) => println!("{}", b),
                Value::SmallStr { len, data } => {
                    let s = std::str::from_utf8(&data[..len as usize]).unwrap_or("");
                    println!("{}", s);
                }
                _ => println!("{:?}", value),
            }
        }
    }
}
#[no_mangle]
pub extern "C" fn iris_push_f32_logic(engine: *mut IrisEngine, value: f32) {
    unsafe {
        (&mut *engine).stack.push(Value::F32(value));
    }
}
#[no_mangle]
pub extern "C" fn iris_push_f64_logic(engine: *mut IrisEngine, value: f64) {
    unsafe {
        (&mut *engine).stack.push(Value::F64(value));
    }
}
#[no_mangle]
pub extern "C" fn iris_push_str(engine: *mut IrisEngine, str_ptr: *const u8, len: usize) {
    unsafe {
        let slice = std::slice::from_raw_parts(str_ptr, len);
        if let Ok(s) = std::str::from_utf8(slice) {
            (*engine).stack.push(Value::Str(std::rc::Rc::new(s.to_string())));
        }
    }
}
#[no_mangle]
pub extern "C" fn iris_push_bool_logic(engine: *mut IrisEngine, value: bool) {
    unsafe {
        let engine_ref = &mut *engine;

        engine_ref.stack.push(Value::Bool(value));
    }
}
#[no_mangle]
pub extern "C" fn iris_push_i32_logic(engine: *mut IrisEngine, value: i32) {
    unsafe {
        let engine_ref = &mut *engine;

        engine_ref.stack.push(Value::I32(value));
    }
}
#[no_mangle]
pub extern "C" fn iris_push_i64_logic(engine: *mut IrisEngine, value: i64) {
    unsafe {
        let engine_ref = &mut *engine;

        engine_ref.stack.push(Value::I64(value));
    }
}
#[no_mangle]
pub extern "C" fn iris_get_global_id(engine: *mut IrisEngine) -> i64 {
    unsafe { (*engine).global_id as i64 }
}
#[no_mangle]
pub extern "C" fn iris_get_thread_idx(engine: *mut IrisEngine) -> i64 {
    unsafe { (*engine).thread_idx as i64 }
}
#[no_mangle]
pub extern "C" fn iris_get_block_idx(engine: *mut IrisEngine) -> i64 {
    unsafe { (*engine).block_idx as i64 }
}
#[no_mangle]
pub extern "C" fn iris_spawn_detached(name_ptr: *const u8, name_len: usize) {
    let slice = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
    if let Ok(name) = std::str::from_utf8(slice) {
        if let Some(paper) = crate::vm::pool::get_global_paper(name) {
            crate::vm::pool::IrisThreadPool::global().spawn(move || {
                let mut vm = IrisEngine::new();
                let _ = paper.run_vm(&mut vm);
            });
        }
    }
}
