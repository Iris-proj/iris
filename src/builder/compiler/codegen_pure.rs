use super::*;

impl<'ctx> RuntimeFunctionCompiler<'ctx> {
    pub fn predeclare_paper_pure(&self, paper: &Paper) -> FunctionValue<'ctx> {
        let mut leading_params = 0usize;
        if paper.name != "main" {
            while leading_params < paper.parts.len() {
                if matches!(paper.parts[leading_params], Part::StoreLocal(_)) {
                    leading_params += 1;
                } else {
                    break;
                }
            }
        }
        let ret_struct_sz = paper
            .return_struct_size
            .or_else(|| self.return_struct_sizes.get(&paper.name).copied());
        let is_sret = ret_struct_sz.map_or(false, |sz| sz > 16);
        let is_small_pair = ret_struct_sz.map_or(false, |sz| sz > 8 && sz <= 16);
        let ptr_type = self.context.ptr_type(AddressSpace::from(0));
        let mut param_types: Vec<inkwell::types::BasicMetadataTypeEnum<'ctx>> = Vec::new();
        if is_sret {
            param_types.push(ptr_type.into());
        }
        for _ in 0..leading_params {
            param_types.push(self.i64_type.into());
        }
        let pure_fn_type = if is_sret {
            self.null_type.fn_type(&param_types, false)
        } else if is_small_pair {
            let pair_ty = self.context.struct_type(&[self.i64_type.into(), self.i64_type.into()], false);
            pair_ty.fn_type(&param_types, false)
        } else {
            self.i64_type.fn_type(&param_types, false)
        };
        let function = self
            .module
            .get_function(paper.name.as_str())
            .unwrap_or_else(|| self.module.add_function(paper.name.as_str(), pure_fn_type, None));
        if is_sret {
            let sret_id = inkwell::attributes::Attribute::get_named_enum_kind_id("sret");
            if sret_id != 0 {
                let sz = ret_struct_sz.unwrap();
                let words = ((sz + 7) / 8) as u32;
                let sret_arr_ty = self.i64_type.array_type(words);
                function.add_attribute(
                    inkwell::attributes::AttributeLoc::Param(0),
                    self.context.create_type_attribute(sret_id, sret_arr_ty.into()),
                );
            }
        }
        function.set_call_conventions(inkwell::llvm_sys::LLVMCallConv::LLVMFastCallConv as u32);
        function
    }

    pub fn compile_paper_function_pure(
        &self,
        paper: &Paper,
    ) -> Option<FunctionValue<'ctx>> {
        let mut val_stack = DualStack::new();
        let mut vector_values: Vec<inkwell::values::VectorValue<'ctx>> = vec![];
        let mut locals_map: std::collections::HashMap<String, inkwell::values::PointerValue<'ctx>> = std::collections::HashMap::new();
        let mut region_stack: Vec<u32> = Vec::new();

        let mut leading_params = 0usize;
        if paper.name != "main" {
            while leading_params < paper.parts.len() {
                if matches!(paper.parts[leading_params], Part::StoreLocal(_)) {
                    leading_params += 1;
                } else {
                    break;
                }
            }
        }
        let ret_struct_sz = paper
            .return_struct_size
            .or_else(|| self.return_struct_sizes.get(&paper.name).copied());
        let is_sret = ret_struct_sz.map_or(false, |sz| sz > 16);
        let is_small_single = ret_struct_sz.map_or(false, |sz| sz <= 8);
        let is_small_pair = ret_struct_sz.map_or(false, |sz| sz > 8 && sz <= 16);
        let ptr_type_sig = self.context.ptr_type(AddressSpace::from(0));
        let mut param_types: Vec<inkwell::types::BasicMetadataTypeEnum<'ctx>> = Vec::new();
        if is_sret {
            param_types.push(ptr_type_sig.into());
        }
        for _ in 0..leading_params {
            param_types.push(self.i64_type.into());
        }
        let pair_ty = self.context.struct_type(&[self.i64_type.into(), self.i64_type.into()], false);
        let pure_fn_type = if is_sret {
            self.null_type.fn_type(&param_types, false)
        } else if is_small_pair {
            pair_ty.fn_type(&param_types, false)
        } else {
            self.i64_type.fn_type(&param_types, false)
        };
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
        match paper.inline_hint {
            crate::builder::paper::InlineHint::AlwaysInline => {
                let id = inkwell::attributes::Attribute::get_named_enum_kind_id("alwaysinline");
                if id != 0 {
                    function.add_attribute(
                        inkwell::attributes::AttributeLoc::Function,
                        self.context.create_enum_attribute(id, 0),
                    );
                }
            }
            crate::builder::paper::InlineHint::NeverInline => {
                let id = inkwell::attributes::Attribute::get_named_enum_kind_id("noinline");
                if id != 0 {
                    function.add_attribute(
                        inkwell::attributes::AttributeLoc::Function,
                        self.context.create_enum_attribute(id, 0),
                    );
                }
            }
            crate::builder::paper::InlineHint::Cold => {
                let id = inkwell::attributes::Attribute::get_named_enum_kind_id("cold");
                if id != 0 {
                    function.add_attribute(
                        inkwell::attributes::AttributeLoc::Function,
                        self.context.create_enum_attribute(id, 0),
                    );
                }
            }
            crate::builder::paper::InlineHint::Default => {}
        }
        function.set_call_conventions(inkwell::llvm_sys::LLVMCallConv::LLVMFastCallConv as u32);

        for i in 0..function.count_params() {
            let param = function.get_nth_param(i).unwrap();
            if param.is_pointer_value() {
                let meta_opt = paper.mem_meta.get(i as usize);
                if meta_opt.map_or(true, |m| m.noalias) {
                    let noalias_id = inkwell::attributes::Attribute::get_named_enum_kind_id("noalias");
                    if noalias_id != 0 {
                        function.add_attribute(
                            inkwell::attributes::AttributeLoc::Param(i),
                            self.context.create_enum_attribute(noalias_id, 0),
                        );
                    }
                }
                if let Some(m) = meta_opt {
                    if m.nonnull {
                        let id = inkwell::attributes::Attribute::get_named_enum_kind_id("nonnull");
                        if id != 0 {
                            function.add_attribute(
                                inkwell::attributes::AttributeLoc::Param(i),
                                self.context.create_enum_attribute(id, 0),
                            );
                        }
                    }
                    if m.readonly {
                        let id = inkwell::attributes::Attribute::get_named_enum_kind_id("readonly");
                        if id != 0 {
                            function.add_attribute(
                                inkwell::attributes::AttributeLoc::Param(i),
                                self.context.create_enum_attribute(id, 0),
                            );
                        }
                    }
                    if m.align > 0 {
                        let id = inkwell::attributes::Attribute::get_named_enum_kind_id("align");
                        if id != 0 {
                            function.add_attribute(
                                inkwell::attributes::AttributeLoc::Param(i),
                                self.context.create_enum_attribute(id, m.align as u64),
                            );
                        }
                    }
                    if let Some(bytes) = m.dereferenceable_bytes {
                        let id = inkwell::attributes::Attribute::get_named_enum_kind_id("dereferenceable");
                        if id != 0 {
                            function.add_attribute(
                                inkwell::attributes::AttributeLoc::Param(i),
                                self.context.create_enum_attribute(id, bytes),
                            );
                        }
                    }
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
        let entry_alloca = |ty: inkwell::types::BasicTypeEnum<'ctx>, name: &str| -> inkwell::values::PointerValue<'ctx> {
            let eb = self.context.create_builder();
            if let Some(first) = basic_block.get_first_instruction() {
                eb.position_before(&first);
            } else {
                eb.position_at_end(basic_block);
            }
            eb.build_alloca(ty, name).unwrap()
        };
        builder.position_at_end(basic_block);
        let mut local_is_float: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut local_is_bool: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut local_is_str: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        let mut struct_str_fields: std::collections::HashSet<(String, usize)> = std::collections::HashSet::new();
        let mut try_targets: Vec<String> = Vec::new();

        let ptr_type = self.context.ptr_type(AddressSpace::from(0));
        let sret_ptr = if is_sret {
            function.get_nth_param(0).map(|p| p.into_pointer_value())
        } else {
            None
        };
        let param_offset = if is_sret { 1usize } else { 0usize };
        for i in 0..leading_params {
            if let Some(p) = function.get_nth_param((i + param_offset) as u32) {
                val_stack.push_int(p.into_int_value());
            }
        }
        let puts_fn = self.module.get_function("puts")
            .unwrap_or_else(|| self.module.add_function("puts", self.i32_type.fn_type(&[ptr_type.into()], false), None));
        let printf_fn = self.module.get_function("printf")
            .unwrap_or_else(|| self.module.add_function("printf", self.i32_type.fn_type(&[ptr_type.into()], true), None));

        let stack_arrays = find_stack_arrays(&paper.parts);
        let active_regions = find_active_regions(&paper.parts, &stack_arrays);
        let mut stack_arr_locals: std::collections::HashMap<String, (inkwell::values::PointerValue<'ctx>, usize)> = std::collections::HashMap::new();
        let mut stack_arr_vals: std::collections::HashMap<inkwell::values::IntValue<'ctx>, (inkwell::values::PointerValue<'ctx>, usize)> = std::collections::HashMap::new();
        let mut pending_stack_arr: Option<(inkwell::values::PointerValue<'ctx>, usize)> = None;
        for (part_idx, part) in paper.parts.clone().into_iter().enumerate() {
            match part {
                Part::Print => {
                    if let Some(sval) = val_stack.pop_str() {
                        let ptr = builder.build_int_to_ptr(sval, ptr_type, "str_ptr").unwrap();
                        let _ = builder.build_call(puts_fn, &[ptr.into()], "puts_call");
                    } else if let Some(fval) = val_stack.pop_float() {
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
                    let ptr_int = builder.build_ptr_to_int(str_val.as_pointer_value(), self.i64_type, "str_int").unwrap();
                    val_stack.push_str(ptr_int);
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
                    if let Some(current_bb) = builder.get_insert_block() {
                        if current_bb.get_terminator().is_none() {
                            if let Some(val) = val_stack.pop_int() {
                                if let (Some(dst), Some(sz)) = (sret_ptr, ret_struct_sz) {
                                    let src = builder.build_int_to_ptr(val, ptr_type, "sret_src").unwrap();
                                    let sz_val = self.i64_type.const_int(sz as u64, false);
                                    let _ = builder.build_memcpy(dst, 8, src, 8, sz_val);
                                    builder.build_return(None).ok();
                                } else if is_small_single {
                                    let src = builder.build_int_to_ptr(val, ptr_type, "ret_s1_src").unwrap();
                                    let w0 = builder.build_load(self.i64_type, src, "ret_s1_w0").unwrap().into_int_value();
                                    builder.build_return(Some(&w0)).ok();
                                } else if is_sret {
                                builder.build_return(None).ok();
                            } else if is_small_pair {
                                    let src = builder.build_int_to_ptr(val, ptr_type, "ret_s2_src").unwrap();
                                    let w0 = builder.build_load(self.i64_type, src, "ret_s2_w0").unwrap().into_int_value();
                                    let p1 = unsafe { builder.build_gep(self.i64_type, src, &[self.i64_type.const_int(1, false)], "ret_s2_p1").unwrap() };
                                    let w1 = builder.build_load(self.i64_type, p1, "ret_s2_w1").unwrap().into_int_value();
                                    let agg = builder.build_insert_value(pair_ty.get_undef(), w0, 0, "ret_s2_0").unwrap();
                                    let agg = builder.build_insert_value(agg, w1, 1, "ret_s2_1").unwrap();
                                    builder.build_return(Some(&agg)).ok();
                                } else {
                                    let ret_val = if val.get_type() == self.i64_type {
                                        val
                                    } else {
                                        builder.build_int_s_extend(val, self.i64_type, "ret_ext").unwrap()
                                    };
                                    builder.build_return(Some(&ret_val)).ok();
                                }
                            } else if is_sret {
                                builder.build_return(None).ok();
                            } else if is_small_pair {
                                builder.build_return(Some(&pair_ty.const_zero())).ok();
                            } else {
                                builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
                            }
                            let dead_bb = self.context.append_basic_block(function, "after_ret");
                            builder.position_at_end(dead_bb);
                        }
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
                    let value = if let Some(f) = val_stack.pop_float() {
                        f
                    } else if let Some(i) = val_stack.pop_int() {
                        let i64_v = if i.get_type() == self.i64_type {
                            i
                        } else {
                            builder.build_int_s_extend(i, self.i64_type, "f2i_sext").unwrap()
                        };
                        builder.build_bit_cast(i64_v, self.f64_type, "f2i_bc").unwrap().into_float_value()
                    } else {
                        self.f64_type.const_float(0.0)
                    };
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
                        if let Some(current_bb) = builder.get_insert_block() {
                            if current_bb.get_terminator().is_none() {
                                builder.build_unconditional_branch(*target_bb).ok();
                            }
                        }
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
                Part::JumpIfNonNull(name) => {
                    let is_nonnull = if let Some(val) = val_stack.pop_int() {
                        if val.get_type() == self.bool_type {
                            val
                        } else {
                            let zero = val.get_type().const_int(0, false);
                            builder.build_int_compare(IntPredicate::NE, val, zero, "nonnull").unwrap()
                        }
                    } else {
                        self.bool_type.const_int(0, false)
                    };
                    if let Some(target_bb) = label_blocks.get(&name) {
                        let fallthrough_bb = self.context.append_basic_block(function, "fallthrough");
                        builder.build_conditional_branch(is_nonnull, *target_bb, fallthrough_bb).ok();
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
                Part::Halt => {
                    if let Some(current_bb) = builder.get_insert_block() {
                        if current_bb.get_terminator().is_none() {
                            let code = val_stack
                                .pop_int()
                                .map(|v| {
                                    if v.get_type() == self.i64_type {
                                        v
                                    } else {
                                        builder.build_int_s_extend(v, self.i64_type, "halt_ext").unwrap_or(v)
                                    }
                                })
                                .unwrap_or_else(|| self.i64_type.const_int(0, false));
                            builder.build_return(Some(&code)).ok();
                            let dead_bb = self.context.append_basic_block(function, "after_halt");
                            builder.position_at_end(dead_bb);
                        }
                    }
                },
                Part::BitwiseNot(_) => {
                    if let Some(val) = val_stack.pop_int() {
                        val_stack.push_int(builder.build_not(val, "not_tmp").unwrap());
                    }
                },
                Part::ReturnVoid => {
                    if let Some(current_bb) = builder.get_insert_block() {
                        if current_bb.get_terminator().is_none() {
                            if is_sret {
                                builder.build_return(None).ok();
                            } else if is_small_pair {
                                builder.build_return(Some(&pair_ty.const_zero())).ok();
                            } else {
                                builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
                            }
                            let dead_bb = self.context.append_basic_block(function, "after_ret");
                            builder.position_at_end(dead_bb);
                        }
                    }
                },
                Part::PushLocal(name) => {
                    if let Some(&(data_ptr, size)) = stack_arr_locals.get(&name) {
                        let data_int = builder.build_ptr_to_int(data_ptr, self.i64_type, "arr_stack_int").unwrap();
                        stack_arr_vals.insert(data_int, (data_ptr, size));
                        val_stack.push_int(data_int);
                        continue;
                    }
                    let alloca = locals_map.entry(name.clone()).or_insert_with(|| {
                        entry_alloca(self.i64_type.into(), &name)
                    });
                    let loaded = builder.build_load(self.i64_type, *alloca, "loc_load").unwrap().into_int_value();
                    if local_is_str.get(&name) == Some(&true) {
                        val_stack.push_str(loaded);
                    } else if local_is_float.get(&name) == Some(&true) {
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
                    if let Some(info) = pending_stack_arr.take() {
                        stack_arr_locals.insert(name.clone(), info);
                    }
                    let alloca = locals_map.entry(name.clone()).or_insert_with(|| {
                        entry_alloca(self.i64_type.into(), "loc")
                    });
                    if let Some(sval) = val_stack.pop_str() {
                        local_is_str.insert(name.clone(), true);
                        local_is_float.insert(name.clone(), false);
                        local_is_bool.insert(name.clone(), false);
                        builder.build_store(*alloca, sval).unwrap();
                    } else if let Some(fval) = val_stack.pop_float() {
                        local_is_str.insert(name.clone(), false);
                        local_is_float.insert(name.clone(), true);
                        local_is_bool.insert(name.clone(), false);
                        let val_f64 = if fval.get_type() == self.f64_type {
                            fval
                        } else {
                            builder.build_float_ext(fval, self.f64_type, "loc_ext_f").unwrap()
                        };
                        let bitcast = builder.build_bit_cast(val_f64, self.i64_type, "f_to_i").unwrap().into_int_value();
                        builder.build_store(*alloca, bitcast).unwrap();
                    } else if let Some(ival) = val_stack.pop_int() {
                        local_is_str.insert(name.clone(), false);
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
                Part::AllocStackStruct(name) | Part::AllocStruct(name) => {
                    let byte_size = self.struct_sizes.get(&name).copied().unwrap_or(64).max(8);
                    let word_count = ((byte_size + 7) / 8) as u32;
                    let arr_ty = self.i64_type.array_type(word_count);
                    let alloca = entry_alloca(arr_ty.into(), "struct_alloc");
                    let ptr_int = builder.build_ptr_to_int(alloca, self.i64_type, "ptr_int").unwrap();
                    val_stack.push_int(ptr_int);
                },
                Part::CreateArray { size, .. } => {
                    if stack_arrays.contains(&part_idx) {
                        let data_ty = self.i64_type.array_type(size as u32);
                        let data_ptr = entry_alloca(data_ty.into(), "arr_data_stack");
                        let mut init_vals = Vec::with_capacity(size);
                        for _ in 0..size {
                            init_vals.push(val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false)));
                        }
                        init_vals.reverse();
                        for (idx, v) in init_vals.into_iter().enumerate() {
                            let slot = unsafe { builder.build_gep(self.i64_type, data_ptr, &[self.i64_type.const_int(idx as u64, false)], "elem_p").unwrap() };
                            let v64 = if v.get_type() == self.i64_type {
                                v
                            } else {
                                builder.build_int_s_extend(v, self.i64_type, "arr_init_ext").unwrap_or(v)
                            };
                            builder.build_store(slot, v64).ok();
                        }
                        let data_int = builder.build_ptr_to_int(data_ptr, self.i64_type, "arr_stack_int").unwrap();
                        pending_stack_arr = Some((data_ptr, size));
                        stack_arr_vals.insert(data_int, (data_ptr, size));
                        val_stack.push_int(data_int);
                    } else {
                        let cap = std::cmp::max(size, 4) * 2;
                        let (hdr_ptr, data_ptr) = if let Some(&region) = region_stack.last() {
                            let hdr_i = self.emit_region_alloc_inline(&builder, function, region, 24, 8);
                            let data_i = self.emit_region_alloc_inline(&builder, function, region, (cap * 8) as u64, 8);
                            (
                                builder.build_int_to_ptr(hdr_i, ptr_type, "arr_hdr").unwrap(),
                                builder.build_int_to_ptr(data_i, ptr_type, "arr_data").unwrap(),
                            )
                        } else {
                            let malloc_fn = self.module.get_function("malloc").unwrap_or_else(|| {
                                self.module.add_function("malloc", ptr_type.fn_type(&[self.i64_type.into()], false), None)
                            });
                            let hdr_call = builder.build_call(malloc_fn, &[self.i64_type.const_int(24, false).into()], "arr_hdr").unwrap();
                            let hdr_p = hdr_call.try_as_basic_value().basic().unwrap().into_pointer_value();
                            let data_call = builder.build_call(malloc_fn, &[self.i64_type.const_int((cap * 8) as u64, false).into()], "arr_data").unwrap();
                            let data_p = data_call.try_as_basic_value().basic().unwrap().into_pointer_value();
                            (hdr_p, data_p)
                        };
                        let len_ptr = hdr_ptr;
                        let cap_ptr = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(1, false)], "cap_p").unwrap() };
                        let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "data_p").unwrap() };
                        builder.build_store(len_ptr, self.i64_type.const_int(size as u64, false)).ok();
                        builder.build_store(cap_ptr, self.i64_type.const_int(cap as u64, false)).ok();
                        builder.build_store(data_slot, data_ptr).ok();
                        let mut init_vals = Vec::with_capacity(size);
                        for _ in 0..size {
                            init_vals.push(val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false)));
                        }
                        init_vals.reverse();
                        for (idx, v) in init_vals.into_iter().enumerate() {
                            let slot = unsafe { builder.build_gep(self.i64_type, data_ptr, &[self.i64_type.const_int(idx as u64, false)], "elem_p").unwrap() };
                            let v64 = if v.get_type() == self.i64_type {
                                v
                            } else {
                                builder.build_int_s_extend(v, self.i64_type, "arr_init_ext").unwrap_or(v)
                            };
                            builder.build_store(slot, v64).ok();
                        }
                        let hdr_int = builder.build_ptr_to_int(hdr_ptr, self.i64_type, "arr_int").unwrap();
                        val_stack.push_int(hdr_int);
                    }
                },
                Part::GetArrayLength => {
                    let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    if let Some(&(_, size)) = stack_arr_vals.get(&hdr_int) {
                        val_stack.push_int(self.i64_type.const_int(size as u64, false));
                    } else {
                        let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "arr_hdr").unwrap();
                        let len_val = builder.build_load(self.i64_type, hdr_ptr, "arr_len").unwrap().into_int_value();
                        val_stack.push_int(len_val);
                    }
                },
                Part::ResizeArray => {
                    let realloc_fn = self.module.get_function("realloc").unwrap_or_else(|| {
                        self.module.add_function("realloc", ptr_type.fn_type(&[ptr_type.into(), self.i64_type.into()], false), None)
                    });
                    let new_len = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "arr_hdr").unwrap();
                    let cap_ptr = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(1, false)], "cap_p").unwrap() };
                    let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "data_p").unwrap() };
                    let cur_cap = builder.build_load(self.i64_type, cap_ptr, "cur_cap").unwrap().into_int_value();
                    let cur_data = builder.build_load(ptr_type, data_slot, "cur_data").unwrap().into_pointer_value();
                    let need_grow = builder.build_int_compare(IntPredicate::SGT, new_len, cur_cap, "need_grow").unwrap();
                    let grow_bb = self.context.append_basic_block(function, "arr_grow");
                    let done_bb = self.context.append_basic_block(function, "arr_resize_done");
                    builder.build_conditional_branch(need_grow, grow_bb, done_bb).ok();
                    builder.position_at_end(grow_bb);
                    let doubled = builder.build_int_mul(cur_cap, self.i64_type.const_int(2, false), "dbl_cap").unwrap();
                    let gt_d = builder.build_int_compare(IntPredicate::SGT, new_len, doubled, "gt_d").unwrap();
                    let new_cap = builder.build_select(gt_d, new_len, doubled, "new_cap").unwrap().into_int_value();
                    let byte_sz = builder.build_int_mul(new_cap, self.i64_type.const_int(8, false), "byte_sz").unwrap();
                    let rc = builder.build_call(realloc_fn, &[cur_data.into(), byte_sz.into()], "arr_realloc").unwrap();
                    let new_data = rc.try_as_basic_value().basic().unwrap().into_pointer_value();
                    builder.build_store(cap_ptr, new_cap).ok();
                    builder.build_store(data_slot, new_data).ok();
                    builder.build_unconditional_branch(done_bb).ok();
                    builder.position_at_end(done_bb);
                    builder.build_store(hdr_ptr, new_len).ok();
                },
                Part::GetArrayElement => {
                    let idx = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let data_ptr = if let Some(&(dp, _)) = stack_arr_vals.get(&hdr_int) {
                        dp
                    } else {
                        let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "arr_hdr").unwrap();
                        let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "data_p").unwrap() };
                        builder.build_load(ptr_type, data_slot, "arr_data").unwrap().into_pointer_value()
                    };
                    let elem_ptr = unsafe { builder.build_gep(self.i64_type, data_ptr, &[idx], "elem_p").unwrap() };
                    let val = builder.build_load(self.i64_type, elem_ptr, "elem_v").unwrap().into_int_value();
                    val_stack.push_int(val);
                },
                Part::SetArrayElement => {
                    let val = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let idx = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let data_ptr = if let Some(&(dp, _)) = stack_arr_vals.get(&hdr_int) {
                        dp
                    } else {
                        let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "arr_hdr").unwrap();
                        let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "data_p").unwrap() };
                        builder.build_load(ptr_type, data_slot, "arr_data").unwrap().into_pointer_value()
                    };
                    let elem_ptr = unsafe { builder.build_gep(self.i64_type, data_ptr, &[idx], "elem_p").unwrap() };
                    let v64 = if val.get_type() == self.i64_type {
                        val
                    } else {
                        builder.build_int_s_extend(val, self.i64_type, "arr_set_ext").unwrap_or(val)
                    };
                    builder.build_store(elem_ptr, v64).ok();
                },
                Part::GetStructField { struct_name, offset, size, .. } => {
                    let base = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let base_ptr = builder.build_int_to_ptr(base, self.context.ptr_type(AddressSpace::from(0)), "base_ptr").unwrap();
                    let offset_val = self.i64_type.const_int(offset as u64, false);
                    let field_ptr = unsafe { builder.build_in_bounds_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
                    let is_str = struct_str_fields.contains(&(struct_name.clone(), offset));
                    let ty = if is_str {
                        self.i64_type
                    } else {
                        match size {
                            Size::S8 => self.i8_type,
                            Size::S16 => self.i16_type,
                            Size::S32 => self.i32_type,
                            _ => self.i64_type,
                        }
                    };
                    let loaded = builder.build_load(ty, field_ptr, "fld").unwrap();
                    if let Some(inst) = loaded.as_instruction_value() {
                        let _ = inst.set_metadata(alias_scope_list, alias_scope_kind);
                    }
                    if is_str {
                        val_stack.push_str(loaded.into_int_value());
                    } else {
                        val_stack.push_int(loaded.into_int_value());
                    }
                },
                Part::SetStructField { struct_name, offset, .. } => {
                    if let Some(sval) = val_stack.pop_str() {
                        struct_str_fields.insert((struct_name.clone(), offset));
                        if let Some(base) = val_stack.ints.last().cloned() {
                            let base_ptr = builder.build_int_to_ptr(base, self.context.ptr_type(AddressSpace::from(0)), "base_ptr").unwrap();
                            let offset_val = self.i64_type.const_int(offset as u64, false);
                            let field_ptr = unsafe { builder.build_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
                            if let Ok(store_inst) = builder.build_store(field_ptr, sval) {
                                let _ = store_inst.set_metadata(alias_scope_list, alias_scope_kind);
                            }
                        }
                    } else if let Some(val) = val_stack.pop_int() {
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
                Part::DeviceMemoryAlloc(_name, size) => {
                    let f = self.get_or_declare_std_function("__iris_std_gpu_alloc").unwrap();
                    let sz = self.i64_type.const_int(size as u64, false);
                    let call = builder.build_call(f, &[sz.into()], "gpu_alloc").unwrap();
                    if let inkwell::values::ValueKind::Basic(v) = call.try_as_basic_value() {
                        val_stack.push_int(v.into_int_value());
                    }
                },
                Part::CopyToDevice(_name) => {
                    let f = self.get_or_declare_std_function("__iris_std_gpu_copy_to").unwrap();
                    let bytes = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let host_ptr = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let handle = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let _ = builder.build_call(f, &[handle.into(), host_ptr.into(), bytes.into()], "gpu_h2d");
                },
                Part::CopyFromDevice(_name) => {
                    let f = self.get_or_declare_std_function("__iris_std_gpu_copy_from").unwrap();
                    let bytes = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let host_ptr = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let handle = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                    let _ = builder.build_call(f, &[handle.into(), host_ptr.into(), bytes.into()], "gpu_d2h");
                },
                Part::KernelLaunch { .. } => {
                    let f = self.get_or_declare_std_function("__iris_std_gpu_init").unwrap();
                    let _ = builder.build_call(f, &[], "gpu_init");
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
                Part::RegionEnter(region) => {
                    if active_regions.contains(&region) {
                        region_stack.push(region);
                        let f = self.get_or_declare_std_function("__iris_std_region_enter").unwrap();
                        let rid = self.i16_type.const_int(region as u64, false);
                        let _ = builder.build_call(f, &[rid.into()], "region_enter");
                    }
                },
                Part::RegionExit(region) => {
                    if active_regions.contains(&region) {
                        if let Some(pos) = region_stack.iter().rposition(|&r| r == region) {
                            region_stack.remove(pos);
                        }
                        let f = self.get_or_declare_std_function("__iris_std_region_exit").unwrap();
                        let rid = self.i16_type.const_int(region as u64, false);
                        let _ = builder.build_call(f, &[rid.into()], "region_exit");
                    }
                },
                Part::RegionAlloc { region, size, align } => {
                    let ptr_int = self.emit_region_alloc_inline(&builder, function, region, size, align);
                    val_stack.push_int(ptr_int);
                },
                Part::OwnAlloc { class_id, flags } => {
                    let f = self.get_or_declare_std_function("__iris_std_own_alloc").unwrap();
                    let cid = self.i16_type.const_int(class_id as u64, false);
                    let fl = self.i8_type.const_int(flags as u64, false);
                    let sz = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(64, false));
                    let sz64 = if sz.get_type() == self.i64_type { sz } else { builder.build_int_z_extend(sz, self.i64_type, "own_sz64").unwrap() };
                    let call = builder.build_call(f, &[cid.into(), fl.into(), sz64.into()], "own_alloc").unwrap();
                    if let inkwell::values::ValueKind::Basic(v) = call.try_as_basic_value() {
                        val_stack.push_int(v.into_int_value());
                    }
                },
                Part::OwnDup => {
                    if let Some(p) = val_stack.ints.last().copied() {
                        let f = self.get_or_declare_std_function("__iris_std_own_dup").unwrap();
                        let _ = builder.build_call(f, &[p.into()], "own_dup");
                    }
                },
                Part::OwnDrop => {
                    if let Some(p) = val_stack.pop_int() {
                        let f = self.get_or_declare_std_function("__iris_std_own_drop").unwrap();
                        let _ = builder.build_call(f, &[p.into()], "own_drop");
                    }
                },
                Part::OwnReuse => {
                    if let Some(p) = val_stack.pop_int() {
                        let f = self.get_or_declare_std_function("__iris_std_own_reuse").unwrap();
                        let cid = self.i16_type.const_int(1, false);
                        let fl = self.i8_type.const_int(crate::builder::part::OWN_FLAG_ACYCLIC as u64, false);
                        let sz = self.i64_type.const_int(64, false);
                        let call = builder.build_call(f, &[p.into(), cid.into(), fl.into(), sz.into()], "own_reuse").unwrap();
                        if let inkwell::values::ValueKind::Basic(v) = call.try_as_basic_value() {
                            val_stack.push_int(v.into_int_value());
                        }
                    }
                },
                Part::WeakRef => {
                    if let Some(p) = val_stack.pop_int() {
                        let f = self.get_or_declare_std_function("__iris_std_weak_ref").unwrap();
                        let call = builder.build_call(f, &[p.into()], "weak_ref").unwrap();
                        if let inkwell::values::ValueKind::Basic(v) = call.try_as_basic_value() {
                            val_stack.push_int(v.into_int_value());
                        }
                    }
                },
                Part::WeakLoad => {
                    if let Some(w) = val_stack.pop_int() {
                        let f = self.get_or_declare_std_function("__iris_std_weak_load").unwrap();
                        let call = builder.build_call(f, &[w.into()], "weak_load").unwrap();
                        if let inkwell::values::ValueKind::Basic(v) = call.try_as_basic_value() {
                            val_stack.push_int(v.into_int_value());
                        }
                    }
                },
                Part::AtomicAdd(size) => {
                    if val_stack.ints.len() >= 2 {
                        let delta = val_stack.pop_int().unwrap();
                        let addr = val_stack.pop_int().unwrap();
                        let ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                        let p = builder.build_int_to_ptr(addr, ptr_type, "atm_ptr").unwrap();
                        let dv = if delta.get_type() == ty { delta } else if delta.get_type().get_bit_width() < ty.get_bit_width() { builder.build_int_s_extend(delta, ty, "atm_ext").unwrap() } else { builder.build_int_truncate(delta, ty, "atm_trc").unwrap() };
                        if let Ok(prev) = builder.build_atomicrmw(inkwell::AtomicRMWBinOp::Add, p, dv, inkwell::AtomicOrdering::SequentiallyConsistent) {
                            let ext = if ty == self.i64_type { prev } else { builder.build_int_s_extend(prev, self.i64_type, "atm_res").unwrap() };
                            val_stack.push_int(ext);
                        }
                    }
                },
                Part::AtomicSub(size) => {
                    if val_stack.ints.len() >= 2 {
                        let delta = val_stack.pop_int().unwrap();
                        let addr = val_stack.pop_int().unwrap();
                        let ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                        let p = builder.build_int_to_ptr(addr, ptr_type, "atm_ptr").unwrap();
                        let dv = if delta.get_type() == ty { delta } else if delta.get_type().get_bit_width() < ty.get_bit_width() { builder.build_int_s_extend(delta, ty, "atm_ext").unwrap() } else { builder.build_int_truncate(delta, ty, "atm_trc").unwrap() };
                        if let Ok(prev) = builder.build_atomicrmw(inkwell::AtomicRMWBinOp::Sub, p, dv, inkwell::AtomicOrdering::SequentiallyConsistent) {
                            let ext = if ty == self.i64_type { prev } else { builder.build_int_s_extend(prev, self.i64_type, "atm_res").unwrap() };
                            val_stack.push_int(ext);
                        }
                    }
                },
                Part::AtomicCas(size) => {
                    if val_stack.ints.len() >= 3 {
                        let new_v = val_stack.pop_int().unwrap();
                        let exp_v = val_stack.pop_int().unwrap();
                        let addr = val_stack.pop_int().unwrap();
                        let ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                        let p = builder.build_int_to_ptr(addr, ptr_type, "cas_ptr").unwrap();
                        let ev = if exp_v.get_type() == ty { exp_v } else { builder.build_int_truncate(exp_v, ty, "cas_e").unwrap() };
                        let nv = if new_v.get_type() == ty { new_v } else { builder.build_int_truncate(new_v, ty, "cas_n").unwrap() };
                        if let Ok(res) = builder.build_cmpxchg(p, ev, nv, inkwell::AtomicOrdering::SequentiallyConsistent, inkwell::AtomicOrdering::SequentiallyConsistent) {
                            let ok = builder.build_extract_value(res, 1, "cas_ok").unwrap().into_int_value();
                            val_stack.push_int(ok);
                        }
                    }
                },
                Part::AtomicLoad { size, ordering } => {
                    if let Some(addr) = val_stack.pop_int() {
                        let ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                        let p = builder.build_int_to_ptr(addr, ptr_type, "aload_ptr").unwrap();
                        let ld = builder.build_load(ty, p, "aload").unwrap();
                        if let Some(inst) = ld.as_instruction_value() {
                            let _ = inst.set_atomic_ordering(Self::map_atomic_ordering(ordering));
                        }
                        let iv = ld.into_int_value();
                        let ext = if ty == self.i64_type { iv } else { builder.build_int_z_extend(iv, self.i64_type, "aload_ext").unwrap() };
                        val_stack.push_int(ext);
                    }
                },
                Part::AtomicStore { size, ordering } => {
                    if val_stack.ints.len() >= 2 {
                        let val = val_stack.pop_int().unwrap();
                        let addr = val_stack.pop_int().unwrap();
                        let ty = match size { Size::S8 => self.i8_type, Size::S16 => self.i16_type, Size::S32 => self.i32_type, _ => self.i64_type };
                        let p = builder.build_int_to_ptr(addr, ptr_type, "astore_ptr").unwrap();
                        let vt = if val.get_type() == ty { val } else if val.get_type().get_bit_width() < ty.get_bit_width() { builder.build_int_z_extend(val, ty, "astore_ext").unwrap() } else { builder.build_int_truncate(val, ty, "astore_trc").unwrap() };
                        if let Ok(st) = builder.build_store(p, vt) {
                            let _ = st.set_atomic_ordering(Self::map_atomic_ordering(ordering));
                        }
                    }
                },
                Part::AtomicFence(ordering) => {
                    let _ = builder.build_fence(Self::map_atomic_ordering(ordering), false, "afence");
                },
                Part::Call(name, args) | Part::CallStd { name, args } => {
                    if let Some(handled) = self.emit_iris_builtin_intrinsic(&name, &builder, function, &mut val_stack, ptr_type) {
                        if handled {
                            continue;
                        }
                    }
                    let func_opt = self.get_or_declare_std_function(&name)
                        .or_else(|| self.module.get_function(&name));
                    if let Some(fn_val) = func_opt {
                        let fn_type = fn_val.get_type();
                        let param_types = fn_type.get_param_types();
                        let callee_ret_sz = self.return_struct_sizes.get(&name).copied();
                        let callee_is_sret = callee_ret_sz.map_or(false, |sz| sz > 16);
                        let callee_is_small_single = callee_ret_sz.map_or(false, |sz| sz <= 8);
                        let callee_is_small_pair = callee_ret_sz.map_or(false, |sz| sz > 8 && sz <= 16);
                        let sret_alloca = if callee_is_sret {
                            let sz = callee_ret_sz.unwrap();
                            let words = ((sz + 7) / 8) as u32;
                            Some(entry_alloca(self.i64_type.array_type(words).into(), "sret_buf"))
                        } else {
                            None
                        };
                        let mut call_args: Vec<inkwell::values::BasicMetadataValueEnum<'ctx>> = Vec::new();
                        let pop_from_stack = args.is_empty() || args.iter().all(|a| matches!(a, Part::Nop));
                        if pop_from_stack {
                            let skip_first = if callee_is_sret { 1usize } else { 0usize };
                            let mut popped = Vec::new();
                            for ty in param_types.iter().skip(skip_first).rev() {
                                if ty.is_pointer_type() {
                                    if let Some(sv) = val_stack.pop_str() {
                                        let p = builder.build_int_to_ptr(sv, ptr_type, "s2p").unwrap();
                                        popped.push(p.into());
                                        continue;
                                    }
                                }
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

                        if let Some(sa) = sret_alloca {
                            call_args.insert(0, sa.into());
                        }
                        let call_res = builder.build_call(fn_val, &call_args, "call_out").unwrap();
                        call_res.set_call_convention(fn_val.get_call_conventions());
                        if let Some(sa) = sret_alloca {
                            let p_int = builder.build_ptr_to_int(sa, self.i64_type, "sret_p2i").unwrap();
                            val_stack.push_int(p_int);
                        } else {
                            match call_res.try_as_basic_value() {
                                inkwell::values::ValueKind::Basic(val) => {
                                    if callee_is_small_single && val.is_int_value() {
                                        let slot = entry_alloca(self.i64_type.array_type(1).into(), "ret_s1_buf");
                                        builder.build_store(slot, val.into_int_value()).ok();
                                        let p_int = builder.build_ptr_to_int(slot, self.i64_type, "ret_s1_p2i").unwrap();
                                        val_stack.push_int(p_int);
                                    } else if callee_is_small_pair && val.is_struct_value() {
                                        let sv = val.into_struct_value();
                                        let w0 = builder.build_extract_value(sv, 0, "ret_s2_e0").unwrap().into_int_value();
                                        let w1 = builder.build_extract_value(sv, 1, "ret_s2_e1").unwrap().into_int_value();
                                        let slot = entry_alloca(self.i64_type.array_type(2).into(), "ret_s2_buf");
                                        builder.build_store(slot, w0).ok();
                                        let p1 = unsafe { builder.build_gep(self.i64_type, slot, &[self.i64_type.const_int(1, false)], "ret_s2_sp1").unwrap() };
                                        builder.build_store(p1, w1).ok();
                                        let p_int = builder.build_ptr_to_int(slot, self.i64_type, "ret_s2_p2i").unwrap();
                                        val_stack.push_int(p_int);
                                    } else if val.is_float_value() {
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
                },
                _ => {}
            }
        }

        if let Some(current_bb) = builder.get_insert_block() {
            if current_bb.get_terminator().is_none() {
                if is_sret {
                    builder.build_return(None).ok();
                } else if is_small_pair {
                    builder.build_return(Some(&pair_ty.const_zero())).ok();
                } else {
                    builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
                }
            }
        }
        for bb in function.get_basic_blocks() {
            if bb.get_terminator().is_none() {
                builder.position_at_end(bb);
                if is_sret {
                    builder.build_return(None).ok();
                } else if is_small_pair {
                    builder.build_return(Some(&pair_ty.const_zero())).ok();
                } else {
                    builder.build_return(Some(&self.i64_type.const_int(0, false))).ok();
                }
            }
        }

        self.optimize_pure_function(function);

        Some(function)
    }

    fn emit_iris_builtin_intrinsic(
        &self,
        name: &str,
        builder: &inkwell::builder::Builder<'ctx>,
        function: FunctionValue<'ctx>,
        val_stack: &mut DualStack<'ctx>,
        ptr_type: inkwell::types::PointerType<'ctx>,
    ) -> Option<bool> {
        let malloc_fn = || {
            self.module.get_function("malloc").unwrap_or_else(|| {
                self.module.add_function("malloc", ptr_type.fn_type(&[self.i64_type.into()], false), None)
            })
        };
        let realloc_fn = || {
            self.module.get_function("realloc").unwrap_or_else(|| {
                self.module.add_function("realloc", ptr_type.fn_type(&[ptr_type.into(), self.i64_type.into()], false), None)
            })
        };
        let strlen_fn = || {
            self.module.get_function("strlen").unwrap_or_else(|| {
                self.module.add_function("strlen", self.i64_type.fn_type(&[ptr_type.into()], false), None)
            })
        };
        let memcpy_fn = || {
            self.module.get_function("memcpy").unwrap_or_else(|| {
                self.module.add_function(
                    "memcpy",
                    ptr_type.fn_type(&[ptr_type.into(), ptr_type.into(), self.i64_type.into()], false),
                    None,
                )
            })
        };

        match name {
            "__iris_str_new" => {
                let src_int = val_stack.pop_str().or_else(|| val_stack.pop_int()).unwrap_or_else(|| self.i64_type.const_int(0, false));
                let src_ptr = builder.build_int_to_ptr(src_int, ptr_type, "s_src").unwrap();
                let slen = builder.build_call(strlen_fn(), &[src_ptr.into()], "s_len").unwrap().try_as_basic_value().basic().unwrap().into_int_value();
                let min_cap = self.i64_type.const_int(16, false);
                let gt = builder.build_int_compare(IntPredicate::SGT, slen, min_cap, "s_gt").unwrap();
                let cap = builder.build_select(gt, slen, min_cap, "s_cap").unwrap().into_int_value();
                let hdr_ptr = builder.build_call(malloc_fn(), &[self.i64_type.const_int(24, false).into()], "s_hdr").unwrap().try_as_basic_value().basic().unwrap().into_pointer_value();
                let alloc_sz = builder.build_int_add(cap, self.i64_type.const_int(1, false), "s_asz").unwrap();
                let data_ptr = builder.build_call(malloc_fn(), &[alloc_sz.into()], "s_data").unwrap().try_as_basic_value().basic().unwrap().into_pointer_value();
                let copy_sz = builder.build_int_add(slen, self.i64_type.const_int(1, false), "s_csz").unwrap();
                builder.build_call(memcpy_fn(), &[data_ptr.into(), src_ptr.into(), copy_sz.into()], "s_cpy").ok();
                let cap_ptr = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(1, false)], "s_cap_p").unwrap() };
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                builder.build_store(hdr_ptr, slen).ok();
                builder.build_store(cap_ptr, cap).ok();
                builder.build_store(data_slot, data_ptr).ok();
                let hdr_int = builder.build_ptr_to_int(hdr_ptr, self.i64_type, "s_hdr_i").unwrap();
                val_stack.push_int(hdr_int);
                Some(true)
            }
            "__iris_str_len" => {
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let len = builder.build_load(self.i64_type, hdr_ptr, "s_len").unwrap().into_int_value();
                val_stack.push_int(len);
                Some(true)
            }
            "__iris_str_get" => {
                let idx = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                let data_ptr = builder.build_load(ptr_type, data_slot, "s_data").unwrap().into_pointer_value();
                let byte_ptr = unsafe { builder.build_gep(self.i8_type, data_ptr, &[idx], "s_bp").unwrap() };
                let ch = builder.build_load(self.i8_type, byte_ptr, "s_ch").unwrap().into_int_value();
                let ch64 = builder.build_int_z_extend(ch, self.i64_type, "s_ch64").unwrap();
                val_stack.push_int(ch64);
                Some(true)
            }
            "__iris_str_push_char" => {
                let ch = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let cap_ptr = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(1, false)], "s_cap_p").unwrap() };
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                let cur_len = builder.build_load(self.i64_type, hdr_ptr, "s_len").unwrap().into_int_value();
                let cur_cap = builder.build_load(self.i64_type, cap_ptr, "s_cap").unwrap().into_int_value();
                let new_len = builder.build_int_add(cur_len, self.i64_type.const_int(1, false), "s_nlen").unwrap();
                let need_grow = builder.build_int_compare(IntPredicate::SGT, new_len, cur_cap, "s_grow").unwrap();
                let grow_bb = self.context.append_basic_block(function, "s_pushc_grow");
                let done_bb = self.context.append_basic_block(function, "s_pushc_done");
                builder.build_conditional_branch(need_grow, grow_bb, done_bb).ok();
                builder.position_at_end(grow_bb);
                let new_cap = builder.build_int_mul(cur_cap, self.i64_type.const_int(2, false), "s_ncap").unwrap();
                let alloc_sz = builder.build_int_add(new_cap, self.i64_type.const_int(1, false), "s_asz").unwrap();
                let cur_data = builder.build_load(ptr_type, data_slot, "s_data_g").unwrap().into_pointer_value();
                let new_data = builder.build_call(realloc_fn(), &[cur_data.into(), alloc_sz.into()], "s_realloc").unwrap().try_as_basic_value().basic().unwrap().into_pointer_value();
                builder.build_store(cap_ptr, new_cap).ok();
                builder.build_store(data_slot, new_data).ok();
                builder.build_unconditional_branch(done_bb).ok();
                builder.position_at_end(done_bb);
                let data_ptr = builder.build_load(ptr_type, data_slot, "s_data").unwrap().into_pointer_value();
                let dst = unsafe { builder.build_gep(self.i8_type, data_ptr, &[cur_len], "s_dst").unwrap() };
                let ch8 = if ch.get_type().get_bit_width() > 8 {
                    builder.build_int_truncate(ch, self.i8_type, "s_tr").unwrap()
                } else {
                    ch
                };
                builder.build_store(dst, ch8).ok();
                let nul_p = unsafe { builder.build_gep(self.i8_type, data_ptr, &[new_len], "s_nul").unwrap() };
                builder.build_store(nul_p, self.i8_type.const_int(0, false)).ok();
                builder.build_store(hdr_ptr, new_len).ok();
                Some(true)
            }
            "__iris_str_concat" => {
                let rhs_int = val_stack.pop_str().or_else(|| val_stack.pop_int()).unwrap_or_else(|| self.i64_type.const_int(0, false));
                let lhs_int = val_stack.pop_str().or_else(|| val_stack.pop_int()).unwrap_or_else(|| self.i64_type.const_int(0, false));
                let lhs_ptr = builder.build_int_to_ptr(lhs_int, ptr_type, "sc_l").unwrap();
                let rhs_ptr = builder.build_int_to_ptr(rhs_int, ptr_type, "sc_r").unwrap();
                let l_len = builder.build_call(strlen_fn(), &[lhs_ptr.into()], "sc_llen").unwrap().try_as_basic_value().basic().unwrap().into_int_value();
                let r_len = builder.build_call(strlen_fn(), &[rhs_ptr.into()], "sc_rlen").unwrap().try_as_basic_value().basic().unwrap().into_int_value();
                let total = builder.build_int_add(l_len, r_len, "sc_tot").unwrap();
                let alloc_sz = builder.build_int_add(total, self.i64_type.const_int(1, false), "sc_asz").unwrap();
                let malloc_fn = self.module.get_function("malloc").unwrap_or_else(|| {
                    self.module.add_function("malloc", ptr_type.fn_type(&[self.i64_type.into()], false), None)
                });
                let buf = builder.build_call(malloc_fn, &[alloc_sz.into()], "sc_buf").unwrap().try_as_basic_value().basic().unwrap().into_pointer_value();
                let memcpy_fn = self.module.get_function("memcpy").unwrap_or_else(|| {
                    self.module.add_function("memcpy", ptr_type.fn_type(&[ptr_type.into(), ptr_type.into(), self.i64_type.into()], false), None)
                });
                builder.build_call(memcpy_fn, &[buf.into(), lhs_ptr.into(), l_len.into()], "sc_cp1").ok();
                let dst2 = unsafe { builder.build_gep(self.i8_type, buf, &[l_len], "sc_dst2").unwrap() };
                builder.build_call(memcpy_fn, &[dst2.into(), rhs_ptr.into(), r_len.into()], "sc_cp2").ok();
                let nul_p = unsafe { builder.build_gep(self.i8_type, buf, &[total], "sc_nul").unwrap() };
                builder.build_store(nul_p, self.i8_type.const_int(0, false)).ok();
                let res_int = builder.build_ptr_to_int(buf, self.i64_type, "sc_int").unwrap();
                val_stack.push_str(res_int);
                Some(true)
            }
            "__iris_str_push_str" => {
                let src_int = val_stack.pop_str().or_else(|| val_stack.pop_int()).unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let src_ptr = builder.build_int_to_ptr(src_int, ptr_type, "s_src").unwrap();
                let add_len = builder.build_call(strlen_fn(), &[src_ptr.into()], "s_alen").unwrap().try_as_basic_value().basic().unwrap().into_int_value();
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let cap_ptr = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(1, false)], "s_cap_p").unwrap() };
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                let cur_len = builder.build_load(self.i64_type, hdr_ptr, "s_len").unwrap().into_int_value();
                let cur_cap = builder.build_load(self.i64_type, cap_ptr, "s_cap").unwrap().into_int_value();
                let new_len = builder.build_int_add(cur_len, add_len, "s_nlen").unwrap();
                let need_grow = builder.build_int_compare(IntPredicate::SGT, new_len, cur_cap, "s_grow").unwrap();
                let grow_bb = self.context.append_basic_block(function, "s_pushs_grow");
                let done_bb = self.context.append_basic_block(function, "s_pushs_done");
                builder.build_conditional_branch(need_grow, grow_bb, done_bb).ok();
                builder.position_at_end(grow_bb);
                let doubled = builder.build_int_mul(cur_cap, self.i64_type.const_int(2, false), "s_dbl").unwrap();
                let gt_d = builder.build_int_compare(IntPredicate::SGT, new_len, doubled, "s_gtd").unwrap();
                let new_cap = builder.build_select(gt_d, new_len, doubled, "s_ncap").unwrap().into_int_value();
                let alloc_sz = builder.build_int_add(new_cap, self.i64_type.const_int(1, false), "s_asz").unwrap();
                let cur_data = builder.build_load(ptr_type, data_slot, "s_data_g").unwrap().into_pointer_value();
                let new_data = builder.build_call(realloc_fn(), &[cur_data.into(), alloc_sz.into()], "s_realloc").unwrap().try_as_basic_value().basic().unwrap().into_pointer_value();
                builder.build_store(cap_ptr, new_cap).ok();
                builder.build_store(data_slot, new_data).ok();
                builder.build_unconditional_branch(done_bb).ok();
                builder.position_at_end(done_bb);
                let data_ptr = builder.build_load(ptr_type, data_slot, "s_data").unwrap().into_pointer_value();
                let dst = unsafe { builder.build_gep(self.i8_type, data_ptr, &[cur_len], "s_dst").unwrap() };
                let copy_sz = builder.build_int_add(add_len, self.i64_type.const_int(1, false), "s_csz").unwrap();
                builder.build_call(memcpy_fn(), &[dst.into(), src_ptr.into(), copy_sz.into()], "s_cpy").ok();
                builder.build_store(hdr_ptr, new_len).ok();
                Some(true)
            }
            "__iris_str_pop" => {
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                let cur_len = builder.build_load(self.i64_type, hdr_ptr, "s_len").unwrap().into_int_value();
                let has_elem = builder.build_int_compare(IntPredicate::SGT, cur_len, self.i64_type.const_int(0, false), "s_has").unwrap();
                let res_alloca = builder.build_alloca(self.i64_type, "s_pop_r").unwrap();
                builder.build_store(res_alloca, self.i64_type.const_int(0, false)).ok();
                let pop_bb = self.context.append_basic_block(function, "s_pop_do");
                let done_bb = self.context.append_basic_block(function, "s_pop_done");
                builder.build_conditional_branch(has_elem, pop_bb, done_bb).ok();
                builder.position_at_end(pop_bb);
                let new_len = builder.build_int_sub(cur_len, self.i64_type.const_int(1, false), "s_nlen").unwrap();
                let data_ptr = builder.build_load(ptr_type, data_slot, "s_data").unwrap().into_pointer_value();
                let bp = unsafe { builder.build_gep(self.i8_type, data_ptr, &[new_len], "s_bp").unwrap() };
                let ch = builder.build_load(self.i8_type, bp, "s_ch").unwrap().into_int_value();
                let ch64 = builder.build_int_z_extend(ch, self.i64_type, "s_ch64").unwrap();
                builder.build_store(bp, self.i8_type.const_int(0, false)).ok();
                builder.build_store(hdr_ptr, new_len).ok();
                builder.build_store(res_alloca, ch64).ok();
                builder.build_unconditional_branch(done_bb).ok();
                builder.position_at_end(done_bb);
                let out = builder.build_load(self.i64_type, res_alloca, "s_pop_out").unwrap().into_int_value();
                val_stack.push_int(out);
                Some(true)
            }
            "__iris_str_clear" => {
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                let data_ptr = builder.build_load(ptr_type, data_slot, "s_data").unwrap().into_pointer_value();
                builder.build_store(data_ptr, self.i8_type.const_int(0, false)).ok();
                builder.build_store(hdr_ptr, self.i64_type.const_int(0, false)).ok();
                Some(true)
            }
            "__iris_str_as_ptr" => {
                let hdr_int = val_stack.pop_int().unwrap_or_else(|| self.i64_type.const_int(0, false));
                let hdr_ptr = builder.build_int_to_ptr(hdr_int, ptr_type, "s_hdr").unwrap();
                let data_slot = unsafe { builder.build_gep(self.i64_type, hdr_ptr, &[self.i64_type.const_int(2, false)], "s_dat_p").unwrap() };
                let data_ptr = builder.build_load(ptr_type, data_slot, "s_data").unwrap().into_pointer_value();
                let p_int = builder.build_ptr_to_int(data_ptr, self.i64_type, "s_p_int").unwrap();
                val_stack.push_str(p_int);
                Some(true)
            }
            "__iris_print" => {
                let printf_fn = self.module.get_function("printf").unwrap_or_else(|| {
                    self.module.add_function("printf", self.i32_type.fn_type(&[ptr_type.into()], true), None)
                });
                if let Some(sval) = val_stack.pop_str() {
                    let fmt = builder.build_global_string_ptr("%s", "fmt_s").unwrap();
                    let ptr = builder.build_int_to_ptr(sval, ptr_type, "str_ptr").unwrap();
                    let _ = builder.build_call(printf_fn, &[fmt.as_pointer_value().into(), ptr.into()], "printf_call");
                } else if let Some(fval) = val_stack.pop_float() {
                    let fmt = builder.build_global_string_ptr("%g", "fmt_f").unwrap();
                    let fval_f64 = if fval.get_type() == self.f64_type {
                        fval
                    } else {
                        builder.build_float_ext(fval, self.f64_type, "ext_f64").unwrap()
                    };
                    let _ = builder.build_call(printf_fn, &[fmt.as_pointer_value().into(), fval_f64.into()], "printf_call");
                } else if let Some(val) = val_stack.pop_int() {
                    if val.get_type() == self.bool_type {
                        let fmt = builder.build_global_string_ptr("%s", "fmt_b").unwrap();
                        let true_str = builder.build_global_string_ptr("true", "str_true").unwrap();
                        let false_str = builder.build_global_string_ptr("false", "str_false").unwrap();
                        let selected = builder.build_select(val, true_str.as_pointer_value(), false_str.as_pointer_value(), "bool_str").unwrap();
                        let _ = builder.build_call(printf_fn, &[fmt.as_pointer_value().into(), selected.into()], "printf_call");
                    } else {
                        let fmt = builder.build_global_string_ptr("%ld", "fmt_i64_no_nl").unwrap();
                        let val_i64 = if val.get_type() == self.i64_type {
                            val
                        } else {
                            builder.build_int_s_extend(val, self.i64_type, "ext_i64").unwrap()
                        };
                        let _ = builder.build_call(printf_fn, &[fmt.as_pointer_value().into(), val_i64.into()], "printf_call");
                    }
                }
                Some(true)
            }
            _ => None,
        }
    }
}

fn find_stack_arrays(parts: &[Part]) -> std::collections::HashSet<usize> {
    let mut out = std::collections::HashSet::new();
    if parts.iter().any(|p| matches!(p, Part::ResizeArray)) {
        return out;
    }
    for (i, p) in parts.iter().enumerate() {
        let Part::CreateArray { size, .. } = p else {
            continue;
        };
        if *size == 0 || *size > 1024 {
            continue;
        }
        let Some(Part::StoreLocal(name)) = parts.get(i + 1) else {
            continue;
        };
        let store_count = parts
            .iter()
            .filter(|q| matches!(q, Part::StoreLocal(n) if n == name))
            .count();
        if store_count != 1 {
            continue;
        }
        let escapes = parts.iter().enumerate().any(|(j, q)| {
            if !matches!(q, Part::PushLocal(n) if n == name) {
                return false;
            }
            matches!(
                parts.get(j + 1),
                Some(
                    Part::ReturnInteger
                        | Part::ReturnVoid
                        | Part::StoreLocal(_)
                        | Part::SetStructField { .. }
                        | Part::Call(_, _)
                        | Part::CallMethod { .. }
                        | Part::AllocateSlice
                        | Part::ResizeArray
                )
            )
        });
        if !escapes {
            out.insert(i);
        }
    }
    out
}

fn find_active_regions(parts: &[Part], stack_arrays: &std::collections::HashSet<usize>) -> std::collections::HashSet<u32> {
    let mut active = std::collections::HashSet::new();
    let mut stack: Vec<u32> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        match p {
            Part::RegionEnter(r) => stack.push(*r),
            Part::RegionExit(r) => {
                if let Some(pos) = stack.iter().rposition(|&x| x == *r) {
                    stack.remove(pos);
                }
            }
            Part::CreateArray { .. } if !stack_arrays.contains(&i) => {
                active.extend(stack.iter().copied());
            }
            Part::RegionAlloc { region, .. } => {
                active.insert(*region);
            }
            _ => {}
        }
    }
    active
}
