use super::*;

impl IrisEngine {
    pub(super) fn handle_rotate_top_three(&mut self) -> Result<(), EngineError> {
        if self.stack.len() < 3 {
            return Err(EngineError::StackUnderflow);
        }
        let c = self.pop_stack()?;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(c);
        self.stack.push(a);
        self.stack.push(b);
        Ok(())
    }

    pub(super) fn handle_peek_stack(&mut self) -> Result<(), EngineError> {
        let offset = self.read_byte()? as usize;
        let value = self.peek_stack(offset)?.clone();
        self.stack.push(value);
        Ok(())
    }

    pub(super) fn handle_roll_stack_items(&mut self) -> Result<(), EngineError> {
        let count = self.read_byte()? as usize;
        if self.stack.len() < count {
            return Err(EngineError::StackUnderflow);
        }
        let top = self.stack.len();
        self.stack[top - count..top].rotate_right(1);
        Ok(())
    }

    pub(super) fn handle_drop_multiple(&mut self) -> Result<(), EngineError> {
        let count = self.read_byte()? as usize;
        if self.stack.len() < count {
            return Err(EngineError::StackUnderflow);
        }
        self.stack.truncate(self.stack.len() - count);
        Ok(())
    }

    pub(super) fn handle_duplicate_multiple(&mut self) -> Result<(), EngineError> {
        let count = self.read_byte()? as usize;
        if self.stack.len() < count {
            return Err(EngineError::StackUnderflow);
        }
        let top = self.stack.len();
        for i in 0..count {
            self.stack.push(self.stack[top - count + i].clone());
        }
        Ok(())
    }

    pub(super) fn handle_swap_top_two_pairs(&mut self) -> Result<(), EngineError> {
        if self.stack.len() < 4 {
            return Err(EngineError::StackUnderflow);
        }
        let d = self.pop_stack()?;
        let c = self.pop_stack()?;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(c);
        self.stack.push(d);
        self.stack.push(a);
        self.stack.push(b);
        Ok(())
    }

    pub(super) fn handle_swap_multiple(&mut self) -> Result<(), EngineError> {
        let count = self.read_byte()? as usize;
        if self.stack.len() < count * 2 {
            return Err(EngineError::StackUnderflow);
        }
        let top = self.stack.len();
        for i in 0..count {
            self.stack.swap(top - 1 - i, top - 1 - i - count);
        }
        Ok(())
    }


    pub(super) fn handle_print_top_of_stack(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        match val {
            Value::Str(ref s) => println!("{}", s),
            Value::I32(v) => println!("{}", v),
            Value::I64(v) => println!("{}", v),
            Value::F32(v) => println!("{}", v),
            Value::F64(v) => println!("{}", v),
            Value::Bool(b) => println!("{}", b),
            Value::SmallStr { len, data } => {
                let s = std::str::from_utf8(&data[..len as usize]).unwrap_or("");
                println!("{}", s);
            }
            _ => println!("{:?}", val),
        }
        Ok(())
    }

}
