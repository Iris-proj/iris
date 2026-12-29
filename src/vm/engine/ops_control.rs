use super::*;

impl IrisEngine {
    pub(super) fn handle_short_jump(&mut self) -> Result<(), EngineError> {
        let offset = self.read_byte()? as i8;
        let frame = self.current_frame_mut()?;
        frame.ip = (frame.ip as isize + offset as isize) as usize;
        Ok(())
    }

    pub(super) fn handle_jump_if_true(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let condition = self.pop_stack()?;
        if condition.is_truthy() {
            let frame = self.current_frame_mut()?;
            frame.ip += offset;
        }
        Ok(())
    }

    pub(super) fn handle_jump_if_null(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let value = self.pop_stack()?;
        if let Value::Null = value {
            let frame = self.current_frame_mut()?;
            frame.ip += offset;
        }
        Ok(())
    }

    pub(super) fn handle_jump_if_non_null(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let value = self.pop_stack()?;
        if !matches!(value, Value::Null) {
            let frame = self.current_frame_mut()?;
            frame.ip += offset;
        }
        Ok(())
    }

    pub(super) fn handle_loop_start_marker(&mut self) -> Result<(), EngineError> {
        let rid = self.read_u16()?;
        let cursor = self.data_stack_cursors[0];
        self.region_stack.push((rid, cursor));
        Ok(())
    }

    pub(super) fn handle_loop_end_marker(&mut self) -> Result<(), EngineError> {
        let rid = self.read_u16()?;
        let old_cursor = self.data_stack_cursors[0];
        if let Some(pos) = self.region_stack.iter().rposition(|(r, _)| *r == rid) {
            let (_, saved_cursor) = self.region_stack.remove(pos);
            self.region_stack.truncate(pos);
            let base = self.data_stacks[0].as_ptr() as usize;
            let lo = base + saved_cursor;
            let hi = base + old_cursor;
            if hi > lo && !self.struct_string_fields.is_empty() {
                self.struct_string_fields.retain(|(addr, _), _| !(*addr >= lo && *addr < hi));
            }
            self.data_stack_cursors[0] = saved_cursor;
        }
        Ok(())
    }

    pub(super) fn handle_tail_call_function(&mut self) -> Result<(), EngineError> {

        self.handle_call_function()
    }

    pub(super) fn handle_table_switch(&mut self) -> Result<(), EngineError> {
        let case_count = self.read_u16()? as usize;
        let default_ip = self.read_u32()? as usize;
        let mut matched_ip: Option<usize> = None;
        let scrut = self.pop_stack()?;
        let scrut_i64 = match scrut {
            Value::I64(v) => v,
            Value::I32(v) => v as i64,
            Value::I16(v) => v as i64,
            Value::I8(v) => v as i64,
            Value::U64(v) => v as i64,
            Value::U32(v) => v as i64,
            Value::U16(v) => v as i64,
            Value::U8(v) => v as i64,
            Value::Bool(b) => if b { 1 } else { 0 },
            _ => i64::MIN,
        };
        for _ in 0..case_count {
            let case_val = self.read_i64()?;
            let target_ip = self.read_u32()? as usize;
            if matched_ip.is_none() && case_val == scrut_i64 {
                matched_ip = Some(target_ip);
            }
        }
        let frame = self.current_frame_mut()?;
        frame.ip = matched_ip.unwrap_or(default_ip);
        Ok(())
    }

    pub(super) fn handle_lookup_switch(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("LookupSwitch is not implemented".to_string()))
    }

    pub(super) fn handle_range_switch(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("RangeSwitch is not implemented".to_string()))
    }

    pub(super) fn handle_catch_exception(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("CatchException is not implemented".to_string()))
    }

    pub(super) fn handle_finally_block(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("FinallyBlock is not implemented".to_string()))
    }

    pub(super) fn handle_unwind_stack(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("UnwindStack is not implemented".to_string()))
    }


    pub(super) fn handle_unconditional_jump(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let frame = self.current_frame_mut()?;
        frame.ip += offset;
        Ok(())
    }

    pub(super) fn handle_jump_if_false(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let condition = self.pop_stack()?;
        let frame = self.current_frame_mut()?;
        if !condition.is_truthy() {
            frame.ip += offset;
        }
        Ok(())
    }

    pub(super) fn handle_loop_jump(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let frame = self.current_frame_mut()?;
        frame.ip -= offset;
        Ok(())
    }

    pub(super) fn handle_call_function(&mut self) -> Result<(), EngineError> {
        let arg_count = self.read_byte()? as usize;
        if arg_count >= self.stack.len() {
            return Err(EngineError::StackUnderflow);
        }
        let callee_pos = self.stack.len() - 1 - arg_count;
        let callee = self.stack[callee_pos].clone();

        match callee {
            Value::Function(func) => {
                match func.kind {
                    crate::vm::function::FunctionKind::Paper => {

                    }
                    crate::vm::function::FunctionKind::Native => {
                        unsafe {
                            func.native.unwrap()(self as *mut IrisEngine);
                        }
                    }
                    crate::vm::function::FunctionKind::Bytecode => {
                        self.stack.remove(callee_pos);
                        self.push_frame(func, arg_count)?;
                    }
                }
            }
            _ => return Err(EngineError::NonCallableValue),
        }
        Ok(())
    }


    pub(super) fn handle_throw_exception(&mut self) -> Result<(), EngineError> {
        let exception = self.pop_stack()?;
        if let Some(try_frame) = self.try_frames.pop() {
            self.current_frame_mut()?.ip = try_frame.ip;
            self.stack.truncate(try_frame.stack_size);
            self.stack.push(exception);
        } else {
            return Err(EngineError::UnhandledException(exception));
        }
        Ok(())
    }

    pub(super) fn handle_begin_try_block(&mut self) -> Result<(), EngineError> {
        let offset = self.read_byte()? as usize;
        self.try_frames.push(TryFrame {
            ip: self.current_frame()?.ip + offset,
            stack_size: self.stack.len(),
        });
        Ok(())
    }

    pub(super) fn handle_end_try_block(&mut self) -> Result<(), EngineError> {
        self.try_frames.pop().ok_or(EngineError::NoTryFrame)?;
        Ok(())
    }

    pub(super) fn handle_return_from_function(&mut self) -> Result<bool, EngineError> {
        let result = self.pop_stack()?;
        let frame = self.frames.pop().ok_or(EngineError::NoActiveCallFrame)?;

        self.stack.truncate(frame.stack_base);
        self.stack.push(result);

        Ok(self.frames.is_empty())
    }

}
