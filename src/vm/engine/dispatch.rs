use super::*;

impl IrisEngine {
    pub fn run(&mut self) -> Result<(), EngineError> {
        while let Some(frame) = self.frames.last_mut() {
            let bytecode = frame.function.bytecode.as_ref().ok_or(EngineError::InvalidOperand("Bytecode not found".to_string()))?;
            if frame.ip >= bytecode.len() {
                self.frames.pop();
                continue;
            }

            let opcode: OpCode = bytecode[frame.ip].into();
            frame.ip += 1;

            match opcode {
                OpCode::Unknown => return Err(EngineError::UnknownOpCode),
                OpCode::NoOperation => {},

                OpCode::PushConstant8 => {
                    let constant = self.read_constant8()?;
                    self.stack.push(constant);
                }
                OpCode::PushConstant16 => {
                    let constant = self.read_constant16()?;
                    self.stack.push(constant);
                }
                OpCode::PushNull => self.stack.push(Value::Null),
                OpCode::PushTrue => self.stack.push(Value::Bool(true)),
                OpCode::PushFalse => self.stack.push(Value::Bool(false)),
                OpCode::PopStack => {
                    self.pop_stack()?;
                }
                OpCode::DuplicateTop => {
                    let value = self.peek_stack(0)?.clone();
                    self.stack.push(value);
                }
                OpCode::SwapTopTwo => {
                    let a = self.pop_stack()?;
                    let b = self.pop_stack()?;
                    self.stack.push(a);
                    self.stack.push(b);
                }
                OpCode::RotateTopThree => self.handle_rotate_top_three()?,
                OpCode::PickStackItem => self.handle_peek_stack()?,
                OpCode::RollStackItems => self.handle_roll_stack_items()?,
                OpCode::PeekStack => self.handle_peek_stack()?,
                OpCode::DropMultiple => self.handle_drop_multiple()?,
                OpCode::DuplicateMultiple => self.handle_duplicate_multiple()?,
                OpCode::SwapTopTwoPairs => self.handle_swap_top_two_pairs()?,
                OpCode::SwapMultiple => self.handle_swap_multiple()?,

                OpCode::LoadImmediateI8 => {
                    let value = self.read_i8()?;
                    self.stack.push(Value::I8(value));
                }
                OpCode::LoadImmediateI16 => {
                    let value = self.read_i16()?;
                    self.stack.push(Value::I16(value));
                }
                OpCode::LoadImmediateI32 => {
                    let value = self.read_i32()?;
                    self.stack.push(Value::I32(value));
                }
                OpCode::LoadImmediateI64 => {
                    let value = self.read_i64()?;
                    self.stack.push(Value::I64(value));
                }
                OpCode::LoadImmediateF32 => {
                    let value = self.read_f32()?;
                    self.stack.push(Value::F32(value));
                }
                OpCode::LoadImmediateF64 => {
                    let value = self.read_f64()?;
                    self.stack.push(Value::F64(value));
                }

                OpCode::GetLocalVariable8 => {
                    let slot = self.read_byte()? as usize;
                    self.handle_get_local_variable(slot)?;
                }
                OpCode::GetLocalVariable16 => {
                    let slot = self.read_u16()? as usize;
                    self.handle_get_local_variable(slot)?
                }
                OpCode::SetLocalVariable8 => {
                    let slot = self.read_byte()? as usize;
                    self.handle_set_local_variable(slot)?;
                }
                OpCode::SetLocalVariable16 => {
                    let slot = self.read_u16()? as usize;
                    self.handle_set_local_variable(slot)?
                }
                OpCode::GetGlobalVariable8 => {
                    let slot = self.read_byte()? as usize;
                    self.handle_get_global_variable(slot)?
                }
                OpCode::DefineGlobalVariable8 => {
                    let slot = self.read_byte()? as usize;
                    self.handle_define_global_variable(slot)?
                }
                OpCode::SetGlobalVariable8 => {
                    let slot = self.read_byte()? as usize;
                    self.handle_set_global_variable(slot)?
                }

                OpCode::GetObjectProperty8 => {
                    let name_index = self.read_byte()? as usize;
                    self.handle_get_object_property(name_index)?
                }
                OpCode::GetObjectProperty16 => {
                    let name_index = self.read_u16()? as usize;
                    self.handle_get_object_property(name_index)?
                }
                OpCode::SetObjectProperty8 => {
                    let name_index = self.read_byte()? as usize;
                    self.handle_set_object_property(name_index)?
                }
                OpCode::SetObjectProperty16 => {
                    let name_index = self.read_u16()? as usize;
                    self.handle_set_object_property(name_index)?
                }
                OpCode::CreateNewInstance => self.handle_create_new_instance()?,
                OpCode::InvokeMethod8 => {
                    let method_name_index = self.read_byte()? as usize;
                    let arg_count = self.read_byte()? as usize;
                    self.handle_invoke_method(method_name_index, arg_count)?
                }
                OpCode::InvokeMethod16 => {
                    let method_name_index = self.read_u16()? as usize;
                    let arg_count = self.read_byte()? as usize;
                    self.handle_invoke_method(method_name_index, arg_count)?
                }
                OpCode::CallDynamicMethod => self.handle_call_dynamic_method()?,
                OpCode::GetSuperClassMethod8 => {
                    let method_name_index = self.read_byte()? as usize;
                    self.handle_get_super_class_method(method_name_index)?
                }
                OpCode::GetSuperClassMethod16 => {
                    let method_name_index = self.read_u16()? as usize;
                    self.handle_get_super_class_method(method_name_index)?
                }
                OpCode::DefineClass8 => {
                    let name_index = self.read_byte()? as usize;
                    self.handle_define_class(name_index)?
                }
                OpCode::DefineClass16 => {
                    let name_index = self.read_u16()? as usize;
                    self.handle_define_class(name_index)?
                }
                OpCode::InitializeClass => self.handle_initialize_class()?,
                OpCode::CheckCastObject => self.handle_check_cast_object()?,
                OpCode::InstanceOfCheck => self.handle_instance_of_check()?,
                OpCode::LoadMethodHandle => self.handle_load_method_handle()?,
                OpCode::BindMethodHandle => self.handle_bind_method_handle()?,
                OpCode::GetVirtualTable => self.handle_get_virtual_table()?,
                OpCode::SetVirtualTable => self.handle_set_virtual_table()?,
                OpCode::AllocateObject => self.handle_allocate_object()?,
                OpCode::FreeObject => self.handle_free_object()?,

                OpCode::UnconditionalJump => self.handle_unconditional_jump()?,
                OpCode::ShortJump => self.handle_short_jump()?,
                OpCode::JumpIfTrue => self.handle_jump_if_true()?,
                OpCode::JumpIfFalse => {
                    self.handle_jump_if_false()?;
                },
                OpCode::JumpIfNull => self.handle_jump_if_null()?,
                OpCode::JumpIfNonNull => self.handle_jump_if_non_null()?,
                OpCode::LoopJump => {
                    self.handle_loop_jump()?;
                },
                OpCode::LoopStartMarker => self.handle_loop_start_marker()?,
                OpCode::LoopEndMarker => self.handle_loop_end_marker()?,
                OpCode::CallFunction => self.handle_call_function()?,
                OpCode::ReturnFromFunction => {
                    if self.handle_return_from_function()? {
                        break;
                    }
                }
                OpCode::TailCallFunction => self.handle_tail_call_function()?,
                OpCode::TableSwitch => self.handle_table_switch()?,
                OpCode::LookupSwitch => self.handle_lookup_switch()?,
                OpCode::RangeSwitch => self.handle_range_switch()?,
                OpCode::ThrowException => self.handle_throw_exception()?,
                OpCode::BeginTryBlock => self.handle_begin_try_block()?,
                OpCode::CatchException => self.handle_catch_exception()?,
                OpCode::FinallyBlock => self.handle_finally_block()?,
                OpCode::EndTryBlock => self.handle_end_try_block()?,
                OpCode::UnwindStack => self.handle_unwind_stack()?,

                OpCode::EqualInt32 => self.handle_equal_int32()?,
                OpCode::EqualInt64 => self.handle_equal_int64()?,
                OpCode::EqualFloat32 => self.handle_equal_float32()?,
                OpCode::EqualFloat64 => self.handle_equal_float64()?,
                OpCode::NotEqualInt32 => self.handle_not_equal_int32()?,
                OpCode::NotEqualInt64 => self.handle_not_equal_int64()?,
                OpCode::NotEqualFloat32 => self.handle_not_equal_float32()?,
                OpCode::NotEqualFloat64 => self.handle_not_equal_float64()?,
                OpCode::GreaterThanInt32 => self.handle_greater_than_int32()?,
                OpCode::LessThanInt32 => {
                    let b = self.stack.pop().ok_or(EngineError::StackUnderflow)?;
                    let a = self.stack.pop().ok_or(EngineError::StackUnderflow)?;
                    match (a, b) {
                        (Value::I32(a_val), Value::I32(b_val)) => self.stack.push(Value::Bool(a_val < b_val)),
                        _ => return Err(EngineError::TypeMismatch("Operands for LessThanInt32 must be I32".to_string())),
                    }
                },
                OpCode::GreaterThanInt64 => self.handle_greater_than_int64()?,
                OpCode::GreaterThanFloat32 => self.handle_greater_than_float32()?,
                OpCode::GreaterThanFloat64 => self.handle_greater_than_float64()?,
                OpCode::LessThanInt64 => self.handle_less_than_int64()?,
                OpCode::LessThanFloat32 => self.handle_less_than_float32()?,
                OpCode::LessThanFloat64 => self.handle_less_than_float64()?,
                OpCode::GreaterOrEqualInt32 => self.handle_greater_or_equal_int32()?,
                OpCode::GreaterOrEqualInt64 => self.handle_greater_or_equal_int64()?,
                OpCode::GreaterOrEqualFloat32 => self.handle_greater_or_equal_float32()?,
                OpCode::GreaterOrEqualFloat64 => self.handle_greater_or_equal_float64()?,
                OpCode::LessOrEqualInt32 => self.handle_less_or_equal_int32()?,
                OpCode::LessOrEqualInt64 => self.handle_less_or_equal_int64()?,
                OpCode::LessOrEqualFloat32 => self.handle_less_or_equal_float32()?,
                OpCode::LessOrEqualFloat64 => self.handle_less_or_equal_float64()?,
                OpCode::CompareAndBranchEqualInt32 => self.handle_compare_and_branch_equal_int32()?,
                OpCode::CompareAndBranchNotEqualInt32 => self.handle_compare_and_branch_not_equal_int32()?,
                OpCode::CompareAndBranchLessThanInt32 => self.handle_compare_and_branch_less_than_int32()?,
                OpCode::CompareAndBranchGreaterThanInt32 => self.handle_compare_and_branch_greater_than_int32()?,

                OpCode::GreaterUnsigned8 => self.handle_greater_unsigned8()?,
                OpCode::GreaterUnsigned16 => self.handle_greater_unsigned16()?,
                OpCode::GreaterUnsigned32 => self.handle_greater_unsigned32()?,
                OpCode::GreaterUnsigned64 => self.handle_greater_unsigned64()?,
                OpCode::LessUnsigned8 => self.handle_less_unsigned8()?,
                OpCode::LessUnsigned16 => self.handle_less_unsigned16()?,
                OpCode::LessUnsigned32 => self.handle_less_unsigned32()?,
                OpCode::LessUnsigned64 => self.handle_less_unsigned64()?,
                OpCode::GreaterOrEqualUnsigned8 => self.handle_greater_or_equal_unsigned8()?,
                OpCode::GreaterOrEqualUnsigned16 => self.handle_greater_or_equal_unsigned16()?,
                OpCode::GreaterOrEqualUnsigned32 => self.handle_greater_or_equal_unsigned32()?,
                OpCode::GreaterOrEqualUnsigned64 => self.handle_greater_or_equal_unsigned64()?,
                OpCode::LessOrEqualUnsigned8 => self.handle_less_or_equal_unsigned8()?,
                OpCode::LessOrEqualUnsigned16 => self.handle_less_or_equal_unsigned16()?,
                OpCode::LessOrEqualUnsigned32 => self.handle_less_or_equal_unsigned32()?,
                OpCode::LessOrEqualUnsigned64 => self.handle_less_or_equal_unsigned64()?,
                OpCode::ConvertInt32ToInt64 => self.handle_convert_int32_to_int64()?,
                OpCode::ConvertInt32ToFloat32 => self.handle_convert_int32_to_float32()?,
                OpCode::ConvertInt32ToFloat64 => self.handle_convert_int32_to_float64()?,
                OpCode::ConvertInt64ToInt32 => self.handle_convert_int64_to_int32()?,
                OpCode::ConvertInt64ToFloat32 => self.handle_convert_int64_to_float32()?,
                OpCode::ConvertInt64ToFloat64 => self.handle_convert_int64_to_float64()?,
                OpCode::ConvertFloat32ToInt32 => self.handle_convert_float32_to_int32()?,
                OpCode::ConvertFloat32ToInt64 => self.handle_convert_float32_to_int64()?,
                OpCode::ConvertFloat32ToFloat64 => self.handle_convert_float32_to_float64()?,
                OpCode::ConvertFloat64ToInt32 => self.handle_convert_float64_to_int32()?,
                OpCode::ConvertFloat64ToInt64 => self.handle_convert_float64_to_int64()?,
                OpCode::ConvertFloat64ToFloat32 => self.handle_convert_float64_to_float32()?,

                OpCode::LogicalAndOperation => self.handle_logical_and_operation()?,
                OpCode::LogicalOrOperation => self.handle_logical_or_operation()?,
                OpCode::LogicalNotOperation => self.handle_logical_not_operation()?,
                OpCode::BooleanAndOperation => self.handle_boolean_and_operation()?,
                OpCode::BooleanOrOperation => self.handle_boolean_or_operation()?,

                OpCode::AddInt32 => {
                    let b = self.stack.pop().ok_or(EngineError::StackUnderflow)?;
                    let a = self.stack.pop().ok_or(EngineError::StackUnderflow)?;
                    match (a, b) {
                        (Value::I32(a_val), Value::I32(b_val)) => self.stack.push(Value::I32(a_val + b_val)),
                        _ => return Err(EngineError::TypeMismatch("Operands for AddInt32 must be I32".to_string())),
                    }
                },
                OpCode::AddInt64 => self.handle_add_int64()?,
                OpCode::AddFloat32 => self.handle_add_float32()?,
                OpCode::AddFloat64 => self.handle_add_float64()?,
                OpCode::SubtractInt32 => self.handle_subtract_int32()?,
                OpCode::SubtractInt64 => self.handle_subtract_int64()?,
                OpCode::SubtractFloat32 => self.handle_subtract_float32()?,
                OpCode::SubtractFloat64 => self.handle_subtract_float64()?,
                OpCode::MultiplyInt32 => self.handle_multiply_int32()?,
                OpCode::MultiplyInt64 => self.handle_multiply_int64()?,
                OpCode::MultiplyFloat32 => self.handle_multiply_float32()?,
                OpCode::MultiplyFloat64 => self.handle_multiply_float64()?,
                OpCode::DivideInt32 => self.handle_divide_int32()?,
                OpCode::DivideInt64 => self.handle_divide_int64()?,
                OpCode::DivideFloat32 => self.handle_divide_float32()?,
                OpCode::DivideFloat64 => self.handle_divide_float64()?,
                OpCode::ModuloInt32 => self.handle_modulo_int32()?,
                OpCode::ModuloInt64 => self.handle_modulo_int64()?,
                OpCode::NegateInt32 => self.handle_negate_int32()?,
                OpCode::NegateInt64 => self.handle_negate_int64()?,
                OpCode::NegateFloat32 => self.handle_negate_float32()?,
                OpCode::NegateFloat64 => self.handle_negate_float64()?,
                OpCode::IncrementInt32 => self.handle_increment_int32()?,
                OpCode::DecrementInt32 => self.handle_decrement_int32()?,
                OpCode::IncrementInt64 => self.handle_increment_int64()?,
                OpCode::DecrementInt64 => self.handle_decrement_int64()?,
                OpCode::AddInt32WithConstant => self.handle_add_int32_with_constant()?,
                OpCode::AddInt64WithConstant => self.handle_add_int64_with_constant()?,
                OpCode::MultiplyInt32WithConstant => self.handle_multiply_int32_with_constant()?,
                OpCode::MultiplyInt64WithConstant => self.handle_multiply_int64_with_constant()?,
                OpCode::FusedMultiplyAddFloat32 => self.handle_fused_multiply_add_float32()?,
                OpCode::FusedMultiplyAddFloat64 => self.handle_fused_multiply_add_float64()?,
                OpCode::AbsoluteInt32 => self.handle_absolute_int32()?,
                OpCode::AbsoluteInt64 => self.handle_absolute_int64()?,
                OpCode::AbsoluteFloat32 => self.handle_absolute_float32()?,
                OpCode::AbsoluteFloat64 => self.handle_absolute_float64()?,
                OpCode::FloorFloat32 => self.handle_floor_float32()?,
                OpCode::CeilFloat32 => self.handle_ceil_float32()?,
                OpCode::RoundFloat32 => self.handle_round_float32()?,
                OpCode::TruncateFloat32 => self.handle_truncate_float32()?,
                OpCode::SquareRootFloat32 => self.handle_square_root_float32()?,
                OpCode::SquareRootFloat64 => self.handle_square_root_float64()?,

                OpCode::BitwiseAndInt32 => self.handle_bitwise_and_int32()?,
                OpCode::BitwiseOrInt32 => self.handle_bitwise_or_int32()?,
                OpCode::BitwiseXorInt32 => self.handle_bitwise_xor_int32()?,
                OpCode::BitwiseNotInt32 => self.handle_bitwise_not_int32()?,
                OpCode::BitwiseAndInt64 => self.handle_bitwise_and_int64()?,
                OpCode::BitwiseOrInt64 => self.handle_bitwise_or_int64()?,
                OpCode::BitwiseXorInt64 => self.handle_bitwise_xor_int64()?,
                OpCode::BitwiseNotInt64 => self.handle_bitwise_not_int64()?,
                OpCode::LeftShiftInt32 => self.handle_left_shift_int32()?,
                OpCode::LeftShiftInt64 => self.handle_left_shift_int64()?,
                OpCode::RightShiftInt32 => self.handle_right_shift_int32()?,
                OpCode::RightShiftInt64 => self.handle_right_shift_int64()?,
                OpCode::UnsignedRightShiftInt32 => self.handle_unsigned_right_shift_int32()?,
                OpCode::UnsignedRightShiftInt64 => self.handle_unsigned_right_shift_int64()?,
                OpCode::RotateLeftInt32 => self.handle_rotate_left_int32()?,
                OpCode::RotateRightInt32 => self.handle_rotate_right_int32()?,

                OpCode::CreateNewArray8 => {
                    let num_elements = self.read_byte()? as usize;
                    self.handle_create_new_array(num_elements)?
                }
                OpCode::CreateNewArray16 => {
                    let num_elements = self.read_u16()? as usize;
                    self.handle_create_new_array(num_elements)?
                }
                OpCode::GetArrayLength => self.handle_get_array_length()?,
                OpCode::ResizeArray => self.handle_resize_array()?,
                OpCode::GetArrayIndexInt32 => self.handle_get_array_index()?,
                OpCode::SetArrayIndexInt32 => self.handle_set_array_index()?,
                OpCode::GetArrayIndexFloat32 => self.handle_get_array_index_float32()?,
                OpCode::SetArrayIndexFloat32 => self.handle_set_array_index_float32()?,
                OpCode::GetArrayIndexFastInt32 => self.handle_get_array_index_fast_int32()?,
                OpCode::SetArrayIndexFastInt32 => self.handle_set_array_index_fast_int32()?,
                OpCode::CreateNewMap8 => {
                    let num_entries = self.read_byte()? as usize;
                    self.handle_create_new_map(num_entries)?
                }
                OpCode::CreateNewMap16 => {
                    let num_entries = self.read_u16()? as usize;
                    self.handle_create_new_map(num_entries)?
                }
                OpCode::MapContainsKey => self.handle_map_contains_key()?,
                OpCode::MapRemoveKey => self.handle_map_remove_key()?,
                OpCode::MapGetOrDefaultValue => self.handle_map_get_or_default_value()?,
                OpCode::GetObjectField8 => {
                    let name_index = self.read_byte()? as usize;
                    self.handle_get_object_field(name_index)?
                }
                OpCode::GetObjectField16 => {
                    let name_index = self.read_u16()? as usize;
                    self.handle_get_object_field(name_index)?
                }
                OpCode::SetObjectField8 => {
                    let name_index = self.read_byte()? as usize;
                    self.handle_set_object_field(name_index)?
                }
                OpCode::SetObjectField16 => {
                    let name_index = self.read_u16()? as usize;
                    self.handle_set_object_field(name_index)?
                }
                OpCode::SpawnDetached => self.handle_spawn_detached()?,

                OpCode::AtomicAddInt32 => self.handle_atomic_add_int32()?,
                OpCode::AtomicSubtractInt32 => self.handle_atomic_subtract_int32()?,
                OpCode::AtomicCompareAndSwapInt32 => self.handle_atomic_compare_and_swap_int32()?,
                OpCode::EnterMonitor => self.handle_enter_monitor()?,
                OpCode::ExitMonitor => self.handle_exit_monitor()?,
                OpCode::YieldCurrentThread => self.handle_yield_current_thread()?,

                OpCode::CallWithInlineCache => self.handle_call_with_inline_cache()?,
                OpCode::CallWithInlineCacheInline => self.handle_call_with_inline_cache_inline()?,
                OpCode::GetPropertyWithInlineCache => self.handle_get_property_with_inline_cache()?,
                OpCode::GetPropertyWithInlineCacheInline => self.handle_get_property_with_inline_cache_inline()?,
                OpCode::SetPropertyWithInlineCache => self.handle_set_property_with_inline_cache()?,
                OpCode::LoadMethodInlineCache => self.handle_load_method_inline_cache()?,
                OpCode::MegamorphicMethodCall => self.handle_megamorphic_method_call()?,

                OpCode::PrintTopOfStack => {
                    self.handle_print_top_of_stack()?;
                },
                OpCode::Print => {
                    if let Ok(val) = self.pop_stack() {
                        crate::vm::gpu::print_vm_value(&val);
                    }
                }
                OpCode::Add => self.handle_add_generic()?,
                OpCode::Halt => {
                    self.frames.clear();
                    return Ok(());
                }

                OpCode::AllocStackStruct => self.handle_alloc_stack_struct()?,
                OpCode::AllocStruct => self.handle_alloc_struct()?,
                OpCode::GetStructField => self.handle_get_struct_field()?,
                OpCode::SetStructField => self.handle_set_struct_field()?,
                OpCode::GetStructFieldPtr => self.handle_get_struct_field_ptr()?,
                OpCode::CallMethod => self.handle_call_method()?,
                OpCode::AllocRaw => self.handle_alloc_raw()?,
                OpCode::FreeRaw => self.handle_free_raw()?,
                OpCode::LoadPtr => self.handle_load_ptr()?,
                OpCode::StorePtr => self.handle_store_ptr()?,
                OpCode::OffsetPtr => self.handle_offset_ptr()?,

                OpCode::KernelLaunch => self.handle_kernel_launch()?,
                OpCode::DeviceMemoryAlloc => self.handle_device_memory_alloc()?,
                OpCode::CopyToDevice => self.handle_copy_to_device()?,
                OpCode::CopyFromDevice => self.handle_copy_from_device()?,

                OpCode::AddInt8 => self.handle_add_int8()?,
                OpCode::AddInt16 => self.handle_add_int16()?,
                OpCode::SubtractInt8 => self.handle_sub_int8()?,
                OpCode::SubtractInt16 => self.handle_sub_int16()?,
                OpCode::MultiplyInt8 => self.handle_mul_int8()?,
                OpCode::MultiplyInt16 => self.handle_mul_int16()?,
                OpCode::DivideInt8 => self.handle_div_int8()?,
                OpCode::DivideInt16 => self.handle_div_int16()?,
                OpCode::DivideUnsigned32 => self.handle_div_unsigned_32()?,
                OpCode::DivideUnsigned64 => self.handle_div_unsigned_64()?,
                OpCode::ModuloFloat32 => self.handle_modulo_float32()?,
                OpCode::ModuloFloat64 => self.handle_modulo_float64()?,
            }
        }
        Ok(())
    }

    pub fn execute_paper(&mut self, paper: &crate::builder::paper::Paper) -> Result<Option<Value>, EngineError> {

        for part in &paper.parts {
            if let crate::builder::part::Part::KernelLaunch { grid_dim, block_dim, body, .. } = part {
                let sub_paper = crate::builder::paper::Paper::new("VmKernel", body.clone());
                let total_blocks = (grid_dim.0 * grid_dim.1 * grid_dim.2) as usize;
                let threads_per_block = (block_dim.0 * block_dim.1 * block_dim.2) as usize;
                let mut last_res = None;
                for b in 0..total_blocks {
                    for t in 0..threads_per_block {
                        let gid = b * threads_per_block + t;
                        let mut sub_vm = IrisEngine::new().with_thread_context(gid, t, b);
                        last_res = sub_vm.execute_paper(&sub_paper)?;
                    }
                }
                return Ok(last_res);
            }
        }

        let context = inkwell::context::Context::create();
        let module = context.create_module(&paper.name);
        let rfc = crate::builder::compiler::RuntimeFunctionCompiler::new(&context, module);
        let chunk = rfc
            .ivm_compile_with_structs(paper.clone(), &self.struct_sizes)
            .ok_or_else(|| EngineError::InvalidOperand("Failed to compile Paper to bytecode".into()))?;

        let function = Rc::new(Function::new_bytecode(paper.name.clone(), 0, chunk.code, chunk.constants));
        self.stack.push(Value::I64(self.global_id as i64));
        self.stack.push(Value::I64(self.thread_idx as i64));
        self.stack.push(Value::I64(self.block_idx as i64));
        self.push_frame(function, 3)?;
        self.run()?;
        Ok(self.stack.pop())
    }

}
