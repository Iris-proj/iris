use super::*;

impl<'ctx> NativeCompiler<'ctx> {
    pub fn emit_main(&self, entry_func_name: &str) -> Result<FunctionValue<'ctx>, String> {
        let i8_type = self.context.i8_type();
        let i32_type = self.context.i32_type();
        let i64_type = self.context.i64_type();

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

        let main_fn = if let Some(existing) = self.rfc.module.get_function("main") {
            if existing.count_basic_blocks() > 0 {
                return Ok(existing);
            }
            existing
        } else {
            let main_type = i32_type.fn_type(&[], false);
            self.rfc.module.add_function("main", main_type, None)
        };

        let entry_func = self.rfc.module.get_function(entry_func_name)
            .ok_or_else(|| format!("Entry function '{}' not found in module", entry_func_name))?;

        let bb = self.context.append_basic_block(main_fn, "entry");
        let builder = self.context.create_builder();
        builder.position_at_end(bb);

        let eng_alloca = builder.build_alloca(engine_struct_type, "native_engine").unwrap();

        let top_ptr = unsafe { builder.build_gep(engine_struct_type, eng_alloca, &[i32_type.const_int(0, false), i32_type.const_int(2, false)], "top_ptr").unwrap() };
        builder.build_store(top_ptr, i64_type.const_int(0, false)).unwrap();
        let gid_ptr = unsafe { builder.build_gep(engine_struct_type, eng_alloca, &[i32_type.const_int(0, false), i32_type.const_int(3, false)], "gid_ptr").unwrap() };
        builder.build_store(gid_ptr, i64_type.const_int(0, false)).unwrap();
        let tid_ptr = unsafe { builder.build_gep(engine_struct_type, eng_alloca, &[i32_type.const_int(0, false), i32_type.const_int(4, false)], "tid_ptr").unwrap() };
        builder.build_store(tid_ptr, i64_type.const_int(0, false)).unwrap();
        let bid_ptr = unsafe { builder.build_gep(engine_struct_type, eng_alloca, &[i32_type.const_int(0, false), i32_type.const_int(5, false)], "bid_ptr").unwrap() };
        builder.build_store(bid_ptr, i64_type.const_int(0, false)).unwrap();

        builder.build_call(entry_func, &[eng_alloca.into()], "call_entry").unwrap();

        let top = builder.build_load(i64_type, top_ptr, "top").unwrap().into_int_value();
        let has_return = builder.build_int_compare(inkwell::IntPredicate::SGT, top, i64_type.const_int(0, false), "has_ret").unwrap();

        let ret_val_bb = self.context.append_basic_block(main_fn, "ret_val");
        let ret_zero_bb = self.context.append_basic_block(main_fn, "ret_zero");
        builder.build_conditional_branch(has_return, ret_val_bb, ret_zero_bb).unwrap();

        builder.position_at_end(ret_val_bb);
        let last_idx = builder.build_int_sub(top, i64_type.const_int(1, false), "last_idx").unwrap();
        let stack_elem_ptr = unsafe { builder.build_gep(engine_struct_type, eng_alloca, &[i32_type.const_int(0, false), i32_type.const_int(0, false), last_idx], "last_elem").unwrap() };
        let ret_val = builder.build_load(i64_type, stack_elem_ptr, "ret_val").unwrap().into_int_value();
        let ret_i32 = builder.build_int_truncate(ret_val, i32_type, "ret_i32").unwrap();
        builder.build_return(Some(&ret_i32)).unwrap();

        builder.position_at_end(ret_zero_bb);
        builder.build_return(Some(&i32_type.const_int(0, false))).unwrap();

        Ok(main_fn)
    }

    pub fn emit_main_pure(&self, entry_func_name: &str) -> Result<FunctionValue<'ctx>, String> {
        let i32_type = self.context.i32_type();

        let main_fn = if let Some(existing) = self.rfc.module.get_function("main") {
            if existing.count_basic_blocks() > 0 {
                return Ok(existing);
            }
            existing
        } else {
            let main_type = i32_type.fn_type(&[], false);
            self.rfc.module.add_function("main", main_type, None)
        };

        let entry_func = self.rfc.module.get_function(entry_func_name)
            .ok_or_else(|| format!("Entry function '{}' not found in module", entry_func_name))?;

        let bb = self.context.append_basic_block(main_fn, "entry");
        let builder = self.context.create_builder();
        builder.position_at_end(bb);

        let call_res = builder.build_call(entry_func, &[], "call_entry").unwrap();
        call_res.set_call_convention(inkwell::llvm_sys::LLVMCallConv::LLVMFastCallConv as u32);
        let ret_val = match call_res.try_as_basic_value() {
            inkwell::values::ValueKind::Basic(val) => {
                let iv = val.into_int_value();
                if iv.get_type() == i32_type {
                    iv
                } else {
                    builder.build_int_truncate(iv, i32_type, "ret_trunc").unwrap()
                }
            }
            _ => i32_type.const_int(0, false),
        };

        builder.build_return(Some(&ret_val)).unwrap();
        Ok(main_fn)
    }
}
