use super::*;

impl<'ctx> NativeCompiler<'ctx> {
    pub fn emit_native_runtime(&self) -> Result<(), String> {
        let i8_type = self.context.i8_type();
        let i32_type = self.context.i32_type();
        let i64_type = self.context.i64_type();
        let f64_type = self.context.f64_type();
        let _void_type = self.context.void_type();
        let ptr_type = self.context.ptr_type(AddressSpace::from(0));

        let stack_array_type = i64_type.array_type(2048);
        let types_array_type = i8_type.array_type(2048);
        let engine_struct_type = self.context.struct_type(&[
            stack_array_type.into(),
            types_array_type.into(),
            i64_type.into(),
            i64_type.into(),
            i64_type.into(),
            i64_type.into(),
        ], false);

        let puts_fn = self.rfc.module.get_function("puts")
            .unwrap_or_else(|| self.rfc.module.add_function("puts", i32_type.fn_type(&[ptr_type.into()], false), None));
        let printf_fn = self.rfc.module.get_function("printf")
            .unwrap_or_else(|| self.rfc.module.add_function("printf", i32_type.fn_type(&[ptr_type.into()], true), None));

        if let Some(push_i32_fn) = self.rfc.module.get_function("iris_push_i32") {
            if push_i32_fn.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(push_i32_fn, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = push_i32_fn.get_first_param().unwrap().into_pointer_value();
                let val = push_i32_fn.get_nth_param(1).unwrap().into_int_value();
                let val_i64 = builder.build_int_s_extend(val, i64_type, "ext_i64").unwrap();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), top], "stack_elem").unwrap() };
                builder.build_store(stack_elem_ptr, val_i64).unwrap();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), top], "type_elem").unwrap() };
                builder.build_store(type_elem_ptr, i8_type.const_int(0, false)).unwrap();

                let next_top = builder.build_int_add(top, i64_type.const_int(1, false), "next_top").unwrap();
                builder.build_store(top_ptr, next_top).unwrap();
                builder.build_return(None).unwrap();
            }
        }

        if let Some(push_i64_fn) = self.rfc.module.get_function("iris_push_i64") {
            if push_i64_fn.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(push_i64_fn, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = push_i64_fn.get_first_param().unwrap().into_pointer_value();
                let val = push_i64_fn.get_nth_param(1).unwrap().into_int_value();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), top], "stack_elem").unwrap() };
                builder.build_store(stack_elem_ptr, val).unwrap();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), top], "type_elem").unwrap() };
                builder.build_store(type_elem_ptr, i8_type.const_int(0, false)).unwrap();

                let next_top = builder.build_int_add(top, i64_type.const_int(1, false), "next_top").unwrap();
                builder.build_store(top_ptr, next_top).unwrap();
                builder.build_return(None).unwrap();
            }
        }

        if let Some(push_f64_fn) = self.rfc.module.get_function("iris_push_f64") {
            if push_f64_fn.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(push_f64_fn, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = push_f64_fn.get_first_param().unwrap().into_pointer_value();
                let fval = push_f64_fn.get_nth_param(1).unwrap().into_float_value();
                let fval_as_int = builder.build_bit_cast(fval, i64_type, "f_to_i").unwrap().into_int_value();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), top], "stack_elem").unwrap() };
                builder.build_store(stack_elem_ptr, fval_as_int).unwrap();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), top], "type_elem").unwrap() };
                builder.build_store(type_elem_ptr, i8_type.const_int(2, false)).unwrap();

                let next_top = builder.build_int_add(top, i64_type.const_int(1, false), "next_top").unwrap();
                builder.build_store(top_ptr, next_top).unwrap();
                builder.build_return(None).unwrap();
            }
        }

        if let Some(push_f32_fn) = self.rfc.module.get_function("iris_push_f32") {
            if push_f32_fn.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(push_f32_fn, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = push_f32_fn.get_first_param().unwrap().into_pointer_value();
                let fval = push_f32_fn.get_nth_param(1).unwrap().into_float_value();
                let fval_f64 = builder.build_float_ext(fval, f64_type, "ext_f64").unwrap();
                let fval_as_int = builder.build_bit_cast(fval_f64, i64_type, "f_to_i").unwrap().into_int_value();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), top], "stack_elem").unwrap() };
                builder.build_store(stack_elem_ptr, fval_as_int).unwrap();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), top], "type_elem").unwrap() };
                builder.build_store(type_elem_ptr, i8_type.const_int(2, false)).unwrap();

                let next_top = builder.build_int_add(top, i64_type.const_int(1, false), "next_top").unwrap();
                builder.build_store(top_ptr, next_top).unwrap();
                builder.build_return(None).unwrap();
            }
        }

        if let Some(push_bool_fn) = self.rfc.module.get_function("iris_push_bool") {
            if push_bool_fn.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(push_bool_fn, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = push_bool_fn.get_first_param().unwrap().into_pointer_value();
                let val = push_bool_fn.get_nth_param(1).unwrap().into_int_value();
                let val_i64 = builder.build_int_z_extend(val, i64_type, "ext_bool").unwrap();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), top], "stack_elem").unwrap() };
                builder.build_store(stack_elem_ptr, val_i64).unwrap();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), top], "type_elem").unwrap() };
                builder.build_store(type_elem_ptr, i8_type.const_int(3, false)).unwrap();

                let next_top = builder.build_int_add(top, i64_type.const_int(1, false), "next_top").unwrap();
                builder.build_store(top_ptr, next_top).unwrap();
                builder.build_return(None).unwrap();
            }
        }

        if let Some(push_str_fn) = self.rfc.module.get_function("iris_push_str") {
            if push_str_fn.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(push_str_fn, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = push_str_fn.get_first_param().unwrap().into_pointer_value();
                let str_p = push_str_fn.get_nth_param(1).unwrap().into_pointer_value();
                let str_as_int = builder.build_ptr_to_int(str_p, i64_type, "str_int").unwrap();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), top], "stack_elem").unwrap() };
                builder.build_store(stack_elem_ptr, str_as_int).unwrap();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), top], "type_elem").unwrap() };
                builder.build_store(type_elem_ptr, i8_type.const_int(1, false)).unwrap();

                let next_top = builder.build_int_add(top, i64_type.const_int(1, false), "next_top").unwrap();
                builder.build_store(top_ptr, next_top).unwrap();
                builder.build_return(None).unwrap();
            }
        }

        if let Some(print_fn) = self.rfc.module.get_function("iris_print_logic") {
            if print_fn.count_basic_blocks() == 0 {
                let entry_bb = self.context.append_basic_block(print_fn, "entry");
                let do_print_bb = self.context.append_basic_block(print_fn, "do_print");
                let print_str_bb = self.context.append_basic_block(print_fn, "print_str");
                let not_str_bb = self.context.append_basic_block(print_fn, "not_str");
                let not_float_bb = self.context.append_basic_block(print_fn, "not_float");
                let print_float_bb = self.context.append_basic_block(print_fn, "print_float");
                let print_bool_bb = self.context.append_basic_block(print_fn, "print_bool");
                let print_num_bb = self.context.append_basic_block(print_fn, "print_num");
                let end_bb = self.context.append_basic_block(print_fn, "end");

                let builder = self.context.create_builder();
                builder.position_at_end(entry_bb);
                let eng = print_fn.get_first_param().unwrap().into_pointer_value();

                let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
                let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();
                let is_positive = builder.build_int_compare(inkwell::IntPredicate::SGT, top, i64_type.const_int(0, false), "is_pos").unwrap();
                builder.build_conditional_branch(is_positive, do_print_bb, end_bb).unwrap();

                builder.position_at_end(do_print_bb);
                let new_top = builder.build_int_sub(top, i64_type.const_int(1, false), "new_top").unwrap();
                builder.build_store(top_ptr, new_top).unwrap();

                let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(0, false), new_top], "stack_elem").unwrap() };
                let val = builder.build_load(i64_type, stack_elem_ptr, "val").unwrap().into_int_value();

                let type_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(1, false), new_top], "type_elem").unwrap() };
                let ty = builder.build_load(i8_type, type_elem_ptr, "ty").unwrap().into_int_value();

                let is_str = builder.build_int_compare(inkwell::IntPredicate::EQ, ty, i8_type.const_int(1, false), "is_str").unwrap();
                builder.build_conditional_branch(is_str, print_str_bb, not_str_bb).unwrap();

                builder.position_at_end(not_str_bb);
                let is_float = builder.build_int_compare(inkwell::IntPredicate::EQ, ty, i8_type.const_int(2, false), "is_float").unwrap();
                builder.build_conditional_branch(is_float, print_float_bb, not_float_bb).unwrap();

                builder.position_at_end(not_float_bb);
                let is_bool = builder.build_int_compare(inkwell::IntPredicate::EQ, ty, i8_type.const_int(3, false), "is_bool").unwrap();
                builder.build_conditional_branch(is_bool, print_bool_bb, print_num_bb).unwrap();

                builder.position_at_end(print_float_bb);
                let fval = builder.build_bit_cast(val, f64_type, "i_to_f").unwrap().into_float_value();
                let print_dec_fn = self.rfc.get_or_declare_std_function("__iris_std_io_println_dec").unwrap();
                builder.build_call(print_dec_fn, &[fval.into()], "call_print_dec").unwrap();
                builder.build_unconditional_branch(end_bb).unwrap();

                builder.position_at_end(print_bool_bb);
                let true_str = builder.build_global_string_ptr("true", "str_true").unwrap();
                let false_str = builder.build_global_string_ptr("false", "str_false").unwrap();
                let is_nonzero = builder.build_int_compare(inkwell::IntPredicate::NE, val, i64_type.const_int(0, false), "is_nonzero").unwrap();
                let selected = builder.build_select(is_nonzero, true_str.as_pointer_value(), false_str.as_pointer_value(), "sel_str").unwrap();
                builder.build_call(puts_fn, &[selected.into()], "puts_call").unwrap();
                builder.build_unconditional_branch(end_bb).unwrap();

                builder.position_at_end(print_str_bb);
                let s_ptr = builder.build_int_to_ptr(val, ptr_type, "s_ptr").unwrap();
                builder.build_call(puts_fn, &[s_ptr.into()], "puts_call").unwrap();
                builder.build_unconditional_branch(end_bb).unwrap();

                builder.position_at_end(print_num_bb);
                let fmt = builder.build_global_string_ptr("%ld\n", "fmt_i64").unwrap();
                builder.build_call(printf_fn, &[fmt.as_pointer_value().into(), val.into()], "printf_call").unwrap();
                builder.build_unconditional_branch(end_bb).unwrap();

                builder.position_at_end(end_bb);
                builder.build_return(Some(&i8_type.const_int(0, false))).unwrap();
            }
        }

        if let Some(fn_val) = self.rfc.module.get_function("iris_get_global_id") {
            if fn_val.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(fn_val, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = fn_val.get_first_param().unwrap().into_pointer_value();
                let ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(3, false)], "gid_ptr").unwrap() };
                let val = builder.build_load(i64_type, ptr, "gid").unwrap();
                builder.build_return(Some(&val.into_int_value())).unwrap();
            }
        }

        if let Some(fn_val) = self.rfc.module.get_function("iris_get_thread_idx") {
            if fn_val.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(fn_val, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = fn_val.get_first_param().unwrap().into_pointer_value();
                let ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(4, false)], "tidx_ptr").unwrap() };
                let val = builder.build_load(i64_type, ptr, "tidx").unwrap();
                builder.build_return(Some(&val.into_int_value())).unwrap();
            }
        }

        if let Some(fn_val) = self.rfc.module.get_function("iris_get_block_idx") {
            if fn_val.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(fn_val, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                let eng = fn_val.get_first_param().unwrap().into_pointer_value();
                let ptr = unsafe { builder.build_gep(engine_struct_type, eng, &[i32_type.const_int(0, false), i32_type.const_int(5, false)], "bidx_ptr").unwrap() };
                let val = builder.build_load(i64_type, ptr, "bidx").unwrap();
                builder.build_return(Some(&val.into_int_value())).unwrap();
            }
        }

        if let Some(fn_val) = self.rfc.module.get_function("iris_spawn_detached") {
            if fn_val.count_basic_blocks() == 0 {
                let bb = self.context.append_basic_block(fn_val, "entry");
                let builder = self.context.create_builder();
                builder.position_at_end(bb);
                builder.build_return(None).unwrap();
            }
        }

        Ok(())
    }
}
