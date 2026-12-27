use super::*;

impl<'ctx> RuntimeFunctionCompiler<'ctx> {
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
                    let field_ptr = unsafe { builder.build_in_bounds_gep(self.i8_type, base_ptr, &[offset_val], "gep").unwrap() };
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
                    let f = self.get_or_declare_std_function("__iris_std_region_enter").unwrap();
                    let rid = self.i16_type.const_int(region as u64, false);
                    let _ = builder.build_call(f, &[rid.into()], "region_enter");
                },
                Part::RegionExit(region) => {
                    let f = self.get_or_declare_std_function("__iris_std_region_exit").unwrap();
                    let rid = self.i16_type.const_int(region as u64, false);
                    let _ = builder.build_call(f, &[rid.into()], "region_exit");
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
}
