use super::*;

impl IrisEngine {
    pub(super) fn handle_equal_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::I64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::Bool(a_val == b_val));
                Ok(())
            }
            (Value::Str(a_val), Value::Str(b_val)) => {
                self.stack.push(Value::Bool(a_val == b_val));
                Ok(())
            }
            (Value::SmallStr { len: a_len, data: a_buf }, Value::SmallStr { len: b_len, data: b_buf }) => {
                self.stack.push(Value::Bool(a_buf[..a_len as usize] == b_buf[..b_len as usize]));
                Ok(())
            }
            (Value::Str(a_val), Value::SmallStr { len: b_len, data: b_buf }) => {
                self.stack.push(Value::Bool(a_val.as_bytes() == &b_buf[..b_len as usize]));
                Ok(())
            }
            (Value::SmallStr { len: a_len, data: a_buf }, Value::Str(b_val)) => {
                self.stack.push(Value::Bool(&a_buf[..a_len as usize] == b_val.as_bytes()));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected two I64 values for equality comparison".to_string())),
        }
    }

    pub(super) fn handle_equal_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val == b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for equality comparison".to_string()))
        }
    }

    pub(super) fn handle_equal_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val == b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F64 values for equality comparison".to_string()))
        }
    }

    pub(super) fn handle_not_equal_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val != b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for inequality comparison".to_string()))
        }
    }

    pub(super) fn handle_not_equal_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val != b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for inequality comparison".to_string()))
        }
    }

    pub(super) fn handle_not_equal_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val != b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F64 values for inequality comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_than_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_than_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_than_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F64 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_than_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_than_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_than_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F64 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F64 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F64 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_compare_and_branch_equal_int32(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            if a_val == b_val {
                self.current_frame_mut()?.ip += offset;
            }
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for compare and branch".to_string()))
        }
    }

    pub(super) fn handle_compare_and_branch_not_equal_int32(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            if a_val != b_val {
                self.current_frame_mut()?.ip += offset;
            }
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for compare and branch".to_string()))
        }
    }

    pub(super) fn handle_compare_and_branch_less_than_int32(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            if a_val < b_val {
                self.current_frame_mut()?.ip += offset;
            }
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for compare and branch".to_string()))
        }
    }

    pub(super) fn handle_compare_and_branch_greater_than_int32(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            if a_val > b_val {
                self.current_frame_mut()?.ip += offset;
            }
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for compare and branch".to_string()))
        }
    }

    pub(super) fn handle_greater_unsigned8(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U8(a_val), Value::U8(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U8 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_unsigned16(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U16(a_val), Value::U16(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U16 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_unsigned32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U32(a_val), Value::U32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U32 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_unsigned64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U64(a_val), Value::U64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val > b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U64 values for greater than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_unsigned8(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U8(a_val), Value::U8(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U8 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_unsigned16(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U16(a_val), Value::U16(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U16 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_unsigned32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U32(a_val), Value::U32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U32 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_less_unsigned64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U64(a_val), Value::U64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val < b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U64 values for less than comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_unsigned8(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U8(a_val), Value::U8(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U8 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_unsigned16(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U16(a_val), Value::U16(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U16 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_unsigned32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U32(a_val), Value::U32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U32 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_greater_or_equal_unsigned64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U64(a_val), Value::U64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val >= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U64 values for greater or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_unsigned8(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U8(a_val), Value::U8(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U8 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_unsigned16(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U16(a_val), Value::U16(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U16 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_unsigned32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U32(a_val), Value::U32(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U32 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_less_or_equal_unsigned64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::U64(a_val), Value::U64(b_val)) = (a, b) {
            self.stack.push(Value::Bool(a_val <= b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two U64 values for less or equal comparison".to_string()))
        }
    }

    pub(super) fn handle_convert_int32_to_int64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::I64(i as i64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_int32_to_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::F32(i as f32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_int32_to_float64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::F64(i as f64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_int64_to_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::I32(i as i32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_int64_to_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::F32(i as f32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_int64_to_float64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::F64(i as f64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_float32_to_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::I32(f as i32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_float32_to_int64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::I64(f as i64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_float32_to_float64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F64(f as f64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_float64_to_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F64(f) = val {
            self.stack.push(Value::I32(f as i32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F64 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_float64_to_int64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F64(f) = val {
            self.stack.push(Value::I64(f as i64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F64 value for conversion".to_string()))
        }
    }

    pub(super) fn handle_convert_float64_to_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F64(f) = val {
            self.stack.push(Value::F32(f as f32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F64 value for conversion".to_string()))
        }
    }

}
