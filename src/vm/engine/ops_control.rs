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

        Ok(())
    }

    pub(super) fn handle_loop_end_marker(&mut self) -> Result<(), EngineError> {

        Ok(())
    }

    pub(super) fn handle_tail_call_function(&mut self) -> Result<(), EngineError> {

        self.handle_call_function()
    }

    pub(super) fn handle_table_switch(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("TableSwitch is not implemented".to_string()))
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
