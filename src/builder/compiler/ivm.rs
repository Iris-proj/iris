use super::*;

impl<'ctx> RuntimeFunctionCompiler<'ctx> {
    pub fn ivm_compile(
        &self,
        paper: Paper,
    ) -> Option<Chunk> {
        let empty = std::collections::HashMap::new();
        self.ivm_compile_with_structs(paper, &empty)
    }

    pub fn ivm_compile_with_structs(
        &self,
        paper: Paper,
        struct_sizes: &std::collections::HashMap<String, usize>,
    ) -> Option<Chunk> {
        let mut chunk = Chunk::new();
        let mut local_slots: std::collections::HashMap<String, u8> = std::collections::HashMap::new();
        local_slots.insert("global_id".to_string(), 0);
        local_slots.insert("thread_idx".to_string(), 1);
        local_slots.insert("block_idx".to_string(), 2);
        let mut next_slot: u8 = 3;
        let mut labels: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut jumps_to_patch: Vec<(usize, String, bool)> = Vec::new();
        let mut abs_patches: Vec<(usize, String)> = Vec::new();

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
                Part::AllocStackStruct(name) => {
                    let sz = struct_sizes.get(&name).copied().unwrap_or(64).max(16).min(u16::MAX as usize) as u16;
                    chunk.write(OpCode::AllocStackStruct);
                    chunk.write(sz);
                }
                Part::AllocStruct(name) => {
                    let sz = struct_sizes.get(&name).copied().unwrap_or(64).max(16).min(u16::MAX as usize) as u16;
                    chunk.write(OpCode::AllocStruct);
                    chunk.write(sz);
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
                Part::JumpIfNull(target) => {
                    chunk.write(OpCode::JumpIfNull);
                    let patch_pos = chunk.code.len();
                    chunk.write(0u16);
                    jumps_to_patch.push((patch_pos, target, false));
                }
                Part::JumpIfNonNull(target) => {
                    chunk.write(OpCode::JumpIfNonNull);
                    let patch_pos = chunk.code.len();
                    chunk.write(0u16);
                    jumps_to_patch.push((patch_pos, target, false));
                }
                Part::Call(name, args) | Part::CallStd { name, args, .. } => {
                    let const_idx = chunk.add_constant(Value::Str(std::rc::Rc::new(name))) as u16;
                    chunk.write(OpCode::CallMethod);
                    chunk.write(const_idx);
                    chunk.write(args.len() as u8);
                }
                Part::TailCall(..) => chunk.write(OpCode::TailCallFunction),
                Part::TableSwitch { default, cases } => {
                    chunk.write(OpCode::TableSwitch);
                    chunk.write(cases.len() as u16);
                    let def_pos = chunk.code.len();
                    chunk.write(0i32);
                    abs_patches.push((def_pos, default));
                    for (val, lbl) in cases {
                        chunk.write(val);
                        let cpos = chunk.code.len();
                        chunk.write(0i32);
                        abs_patches.push((cpos, lbl));
                    }
                }
                Part::CreateArray { size, .. } => {
                    if size <= u8::MAX as usize {
                        chunk.write(OpCode::CreateNewArray8);
                        chunk.write(size as u8);
                    } else {
                        chunk.write(OpCode::CreateNewArray16);
                        chunk.write(size as u16);
                    }
                }
                Part::CreateMap { .. } => {
                    chunk.write(OpCode::CreateNewMap8);
                    chunk.write(0u8);
                }
                Part::Try(_) => chunk.write(OpCode::BeginTryBlock),
                Part::CallWithCache { .. } => chunk.write(OpCode::CallWithInlineCache),
                Part::GetPropertyWithCache(_) => chunk.write(OpCode::GetPropertyWithInlineCache),
                Part::SetPropertyWithCache(_) => chunk.write(OpCode::SetPropertyWithInlineCache),
                Part::MegamorphicCall { .. } => chunk.write(OpCode::MegamorphicMethodCall),
                Part::MemCopy { .. } => chunk.write(OpCode::NoOperation),
                Part::MemSet { .. } => chunk.write(OpCode::NoOperation),
                Part::Bitcast(..) => chunk.write(OpCode::NoOperation),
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
                Part::RegionEnter(rid) => {
                    chunk.write(OpCode::LoopStartMarker);
                    chunk.write(rid as u16);
                }
                Part::RegionExit(rid) => {
                    chunk.write(OpCode::LoopEndMarker);
                    chunk.write(rid as u16);
                }
                Part::RegionAlloc { size, .. } => {
                    chunk.write(OpCode::AllocStackStruct);
                    chunk.write((size.min(u16::MAX as u64)) as u16);
                }
                Part::OwnAlloc { .. } | Part::OwnReuse => {
                    chunk.write(OpCode::AllocStruct);
                    chunk.write(0u16);
                }
                Part::OwnDup => {
                    chunk.write(OpCode::DuplicateTop);
                    let idx = chunk.add_constant(Value::Str(std::rc::Rc::new("__iris_own_dup".to_string())));
                    chunk.write(OpCode::CallMethod);
                    chunk.write(idx as u16);
                    chunk.write(1u8);
                }
                Part::OwnDrop => {
                    chunk.write(OpCode::FreeRaw);
                }
                Part::WeakRef => {
                    chunk.write(OpCode::DuplicateTop);
                    let idx = chunk.add_constant(Value::Str(std::rc::Rc::new("__iris_weak_ref".to_string())));
                    chunk.write(OpCode::CallMethod);
                    chunk.write(idx as u16);
                    chunk.write(1u8);
                }
                Part::WeakLoad => {
                    let idx = chunk.add_constant(Value::Str(std::rc::Rc::new("__iris_weak_load".to_string())));
                    chunk.write(OpCode::CallMethod);
                    chunk.write(idx as u16);
                    chunk.write(1u8);
                }
                Part::AtomicLoad { size, .. } => {
                    chunk.write(OpCode::LoadPtr);
                    chunk.write(size as u8);
                }
                Part::AtomicStore { size, .. } => {
                    chunk.write(OpCode::StorePtr);
                    chunk.write(size as u8);
                }
                Part::AtomicFence(ordering) => {
                    let helper = match ordering {
                        crate::builder::part::MemoryOrdering::Acquire => "__iris_fence_acq",
                        crate::builder::part::MemoryOrdering::Release => "__iris_fence_rel",
                        crate::builder::part::MemoryOrdering::AcqRel => "__iris_fence_acqrel",
                        crate::builder::part::MemoryOrdering::SeqCst => "__iris_fence_seqcst",
                        crate::builder::part::MemoryOrdering::Relaxed => "__iris_fence_relaxed",
                    };
                    let idx = chunk.add_constant(Value::Str(std::rc::Rc::new(helper.to_string())));
                    chunk.write(OpCode::CallMethod);
                    chunk.write(idx as u16);
                    chunk.write(0u8);
                }
                Part::IntegerToDecimal(_unsigned, to_size) => match to_size {
                    Size::S32 => chunk.write(OpCode::ConvertInt64ToFloat32),
                    _ => chunk.write(OpCode::ConvertInt64ToFloat64),
                },
                Part::DecimalToInteger(_unsigned, to_size) => match to_size {
                    Size::S32 => chunk.write(OpCode::ConvertFloat64ToInt32),
                    _ => chunk.write(OpCode::ConvertFloat64ToInt64),
                },
                Part::BinaryOperation(mode) => match mode {
                    BinaryOperationType::And => chunk.write(OpCode::BitwiseAndInt64),
                    BinaryOperationType::Or => chunk.write(OpCode::BitwiseOrInt64),
                    BinaryOperationType::Xor => chunk.write(OpCode::BitwiseXorInt64),
                    BinaryOperationType::LShift => chunk.write(OpCode::LeftShiftInt64),
                    BinaryOperationType::RShift(signed) => {
                        chunk.write(if signed { OpCode::RightShiftInt64 } else { OpCode::UnsignedRightShiftInt64 });
                    }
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

        for (patch_pos, target_name) in abs_patches {
            let target_pos = labels.get(&target_name).copied().unwrap_or(chunk.code.len()) as u32;
            let bytes = target_pos.to_be_bytes();
            chunk.code[patch_pos] = bytes[0];
            chunk.code[patch_pos + 1] = bytes[1];
            chunk.code[patch_pos + 2] = bytes[2];
            chunk.code[patch_pos + 3] = bytes[3];
        }

        Some(chunk)
    }
}
