use super::*;

impl<'ctx> RuntimeFunctionCompiler<'ctx> {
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
            "__iris_std_free" | "__iris_std_own_dup" | "__iris_std_own_drop" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_region_enter" => {
                i64_type.fn_type(&[self.i16_type.into()], false)
            }
            "__iris_std_region_alloc" => {
                i64_type.fn_type(&[self.i16_type.into(), i64_type.into(), self.i16_type.into()], false)
            }
            "__iris_std_region_exit" => {
                void_type.fn_type(&[self.i16_type.into()], false)
            }
            "__iris_std_own_alloc" => {
                i64_type.fn_type(&[self.i16_type.into(), i8_type.into(), i64_type.into()], false)
            }
            "__iris_std_own_reuse" => {
                i64_type.fn_type(&[i64_type.into(), self.i16_type.into(), i8_type.into(), i64_type.into()], false)
            }
            "__iris_std_weak_ref" | "__iris_std_weak_load" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_collect_cycles" => {
                i64_type.fn_type(&[], false)
            }
            "__iris_std_slab_grow" | "__iris_std_tls_slab_grow" => {
                i64_type.fn_type(&[ptr_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_gpu_init" | "__iris_std_gpu_available" | "__iris_std_gpu_wait" => {
                i32_type.fn_type(&[], false)
            }
            "__iris_std_gpu_alloc" => {
                i64_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_gpu_free" => {
                void_type.fn_type(&[i64_type.into()], false)
            }
            "__iris_std_gpu_copy_to" | "__iris_std_gpu_copy_from" => {
                i32_type.fn_type(&[i64_type.into(), i64_type.into(), i64_type.into()], false)
            }
            "__iris_std_gpu_launch" => {
                i32_type.fn_type(
                    &[
                        ptr_type.into(),
                        i64_type.into(),
                        i32_type.into(),
                        i32_type.into(),
                        i32_type.into(),
                        i64_type.into(),
                    ],
                    false,
                )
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
}
