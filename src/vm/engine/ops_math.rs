use super::*;

impl IrisEngine {
    pub(super) fn handle_boolean_and_operation(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(Value::Bool(a.is_truthy() && b.is_truthy()));
        Ok(())
    }

    pub(super) fn handle_boolean_or_operation(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(Value::Bool(a.is_truthy() || b.is_truthy()));
        Ok(())
    }

    pub(super) fn handle_bitwise_and_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val & b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for bitwise AND".to_string()))
        }
    }

    pub(super) fn handle_bitwise_or_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val | b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for bitwise OR".to_string()))
        }
    }

    pub(super) fn handle_bitwise_xor_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val ^ b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for bitwise XOR".to_string()))
        }
    }

    pub(super) fn handle_bitwise_not_int64(&mut self) -> Result<(), EngineError> {
        let a = self.pop_stack()?;
        if let Value::I64(a_val) = a {
            self.stack.push(Value::I64(!a_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for bitwise NOT".to_string()))
        }
    }

    pub(super) fn handle_left_shift_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val << b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for left shift".to_string()))
        }
    }

    pub(super) fn handle_right_shift_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val >> b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for right shift".to_string()))
        }
    }

    pub(super) fn handle_unsigned_right_shift_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            self.stack.push(Value::I32((a_val as u32 >> b_val as u32) as i32));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for unsigned right shift".to_string()))
        }
    }

    pub(super) fn handle_unsigned_right_shift_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64((a_val as u64 >> b_val as u64) as i64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for unsigned right shift".to_string()))
        }
    }

    pub(super) fn handle_rotate_left_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            self.stack.push(Value::I32(a_val.rotate_left(b_val as u32)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for rotate left".to_string()))
        }
    }

    pub(super) fn handle_rotate_right_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I32(a_val), Value::I32(b_val)) = (a, b) {
            self.stack.push(Value::I32(a_val.rotate_right(b_val as u32)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I32 values for rotate right".to_string()))
        }
    }

    pub(super) fn handle_add_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val.wrapping_add(b_val)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for addition".to_string()))
        }
    }

    pub(super) fn handle_add_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::F32(a_val + b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for addition".to_string()))
        }
    }

    pub(super) fn handle_add_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::F64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val + b_val));
                Ok(())
            }
            (Value::I64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 + b_val));
                Ok(())
            }
            (Value::F64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val + b_val as f64));
                Ok(())
            }
            (Value::I64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 + b_val as f64));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected two numeric values for addition".to_string())),
        }
    }

    pub(super) fn handle_subtract_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val.wrapping_sub(b_val)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for subtraction".to_string()))
        }
    }

    pub(super) fn handle_subtract_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::F32(a_val - b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for subtraction".to_string()))
        }
    }

    pub(super) fn handle_subtract_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::F64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val - b_val));
                Ok(())
            }
            (Value::I64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 - b_val));
                Ok(())
            }
            (Value::F64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val - b_val as f64));
                Ok(())
            }
            (Value::I64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 - b_val as f64));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected two numeric values for subtraction".to_string())),
        }
    }

    pub(super) fn handle_multiply_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            self.stack.push(Value::I64(a_val.wrapping_mul(b_val)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for multiplication".to_string()))
        }
    }

    pub(super) fn handle_multiply_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::F32(a_val * b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for multiplication".to_string()))
        }
    }

    pub(super) fn handle_multiply_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::F64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val * b_val));
                Ok(())
            }
            (Value::I64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 * b_val));
                Ok(())
            }
            (Value::F64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val * b_val as f64));
                Ok(())
            }
            (Value::I64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 * b_val as f64));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected two numeric values for multiplication".to_string())),
        }
    }

    pub(super) fn handle_divide_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;

        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            if b_val == 0 {
                return Err(EngineError::DivisionByZero);
            }
            self.stack.push(Value::I64(a_val / b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for division".to_string()))
        }
    }

    pub(super) fn handle_divide_float32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val)) = (a, b) {
            self.stack.push(Value::F32(a_val / b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two F32 values for division".to_string()))
        }
    }

    pub(super) fn handle_divide_float64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::F64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val / b_val));
                Ok(())
            }
            (Value::I64(a_val), Value::F64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 / b_val));
                Ok(())
            }
            (Value::F64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val / b_val as f64));
                Ok(())
            }
            (Value::I64(a_val), Value::I64(b_val)) => {
                self.stack.push(Value::F64(a_val as f64 / b_val as f64));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected two numeric values for division".to_string())),
        }
    }

    pub(super) fn handle_modulo_int64(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::I64(a_val), Value::I64(b_val)) = (a, b) {
            if b_val == 0 {
                return Err(EngineError::DivisionByZero);
            }
            self.stack.push(Value::I64(a_val % b_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected two I64 values for modulo".to_string()))
        }
    }

    pub(super) fn handle_negate_int64(&mut self) -> Result<(), EngineError> {
        let a = self.pop_stack()?;
        if let Value::I64(a_val) = a {
            self.stack.push(Value::I64(-a_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for negation".to_string()))
        }
    }

    pub(super) fn handle_negate_float32(&mut self) -> Result<(), EngineError> {
        let a = self.pop_stack()?;
        if let Value::F32(a_val) = a {
            self.stack.push(Value::F32(-a_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for negation".to_string()))
        }
    }

    pub(super) fn handle_negate_float64(&mut self) -> Result<(), EngineError> {
        let a = self.pop_stack()?;
        if let Value::F64(a_val) = a {
            self.stack.push(Value::F64(-a_val));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F64 value for negation".to_string()))
        }
    }

    pub(super) fn handle_increment_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::I32(i.wrapping_add(1)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for increment".to_string()))
        }
    }

    pub(super) fn handle_decrement_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::I32(i.wrapping_sub(1)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for decrement".to_string()))
        }
    }

    pub(super) fn handle_increment_int64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::I64(i.wrapping_add(1)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for increment".to_string()))
        }
    }

    pub(super) fn handle_decrement_int64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::I64(i.wrapping_sub(1)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for decrement".to_string()))
        }
    }

    pub(super) fn handle_add_int32_with_constant(&mut self) -> Result<(), EngineError> {
        let constant = self.read_i32()?;
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::I32(i.wrapping_add(constant)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for add with constant".to_string()))
        }
    }

    pub(super) fn handle_add_int64_with_constant(&mut self) -> Result<(), EngineError> {
        let constant = self.read_i64()?;
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::I64(i.wrapping_add(constant)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for add with constant".to_string()))
        }
    }

    pub(super) fn handle_multiply_int32_with_constant(&mut self) -> Result<(), EngineError> {
        let constant = self.read_i32()?;
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::I32(i.wrapping_mul(constant)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for multiply with constant".to_string()))
        }
    }

    pub(super) fn handle_multiply_int64_with_constant(&mut self) -> Result<(), EngineError> {
        let constant = self.read_i64()?;
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::I64(i.wrapping_mul(constant)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for multiply with constant".to_string()))
        }
    }

    pub(super) fn handle_fused_multiply_add_float32(&mut self) -> Result<(), EngineError> {
        let c = self.pop_stack()?;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F32(a_val), Value::F32(b_val), Value::F32(c_val)) = (a, b, c) {
            self.stack.push(Value::F32(a_val.mul_add(b_val, c_val)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected three F32 values for fused multiply-add".to_string()))
        }
    }

    pub(super) fn handle_fused_multiply_add_float64(&mut self) -> Result<(), EngineError> {
        let c = self.pop_stack()?;
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        if let (Value::F64(a_val), Value::F64(b_val), Value::F64(c_val)) = (a, b, c) {
            self.stack.push(Value::F64(a_val.mul_add(b_val, c_val)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected three F64 values for fused multiply-add".to_string()))
        }
    }

    pub(super) fn handle_absolute_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I32(i) = val {
            self.stack.push(Value::I32(i.abs()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I32 value for absolute".to_string()))
        }
    }

    pub(super) fn handle_absolute_int64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::I64(i) = val {
            self.stack.push(Value::I64(i.abs()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an I64 value for absolute".to_string()))
        }
    }

    pub(super) fn handle_absolute_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F32(f.abs()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for absolute".to_string()))
        }
    }

    pub(super) fn handle_absolute_float64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F64(f) = val {
            self.stack.push(Value::F64(f.abs()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F64 value for absolute".to_string()))
        }
    }

    pub(super) fn handle_floor_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F32(f.floor()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for floor".to_string()))
        }
    }

    pub(super) fn handle_ceil_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F32(f.ceil()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for ceil".to_string()))
        }
    }

    pub(super) fn handle_round_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F32(f.round()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for round".to_string()))
        }
    }

    pub(super) fn handle_truncate_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F32(f.trunc()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for truncate".to_string()))
        }
    }

    pub(super) fn handle_square_root_float32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F32(f) = val {
            self.stack.push(Value::F32(f.sqrt()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F32 value for square root".to_string()))
        }
    }

    pub(super) fn handle_square_root_float64(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        if let Value::F64(f) = val {
            self.stack.push(Value::F64(f.sqrt()));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a F64 value for square root".to_string()))
        }
    }


    pub(super) fn handle_add_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;

        if let (Value::Str(s1), Value::Str(s2)) = (&a, &b) {
            let mut new_s = s1.to_string();
            new_s.push_str(s2);
            self.stack.push(Value::Str(Rc::new(new_s)));
            return Ok(());
        }

        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for addition.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for addition.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::I32((val_a as i32).wrapping_add(val_b as i32)),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::F64(val_a + val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::F64(val_a + val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::F64(val_a as f64 + val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_subtract_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for subtraction.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for subtraction.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::I32((val_a as i32).wrapping_sub(val_b as i32)),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::F64(val_a - val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::F64(val_a - val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::F64(val_a as f64 - val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_multiply_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for multiplication.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for multiplication.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::I32((val_a as i32).wrapping_mul(val_b as i32)),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::F64(val_a * val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::F64(val_a * val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::F64(val_a as f64 * val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_divide_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for division.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for division.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => {
                if val_b == 0 {
                    return Err(EngineError::DivisionByZero);
                }
                Value::I32((val_a as i32) / (val_b as i32))
            }
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::F64(val_a / val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::F64(val_a / val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::F64(val_a as f64 / val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_modulo_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for modulo.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for modulo.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => {
                if val_b == 0 {
                    return Err(EngineError::DivisionByZero);
                }
                Value::I64(val_a % val_b)
            }
            (Numeric::Float(_), Numeric::Float(_)) => return Err(EngineError::TypeMismatch("Modulo cannot be applied to floats.".to_string())),
            _ => return Err(EngineError::TypeMismatch("Modulo requires integer operands.".to_string())),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_negate_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        let result = match val {
            Value::I8(x) => Value::I8(-x),
            Value::I16(x) => Value::I16(-x),
            Value::I32(x) => Value::I32(-x),
            Value::I64(x) => Value::I64(-x),
            Value::I128(x) => Value::I128(-x),
            Value::F32(x) => Value::F32(-x),
            Value::F64(x) => Value::F64(-x),
            _ => return Err(EngineError::TypeMismatch("Negate operation on non-numeric type".to_string())),
        };
        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_equal_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(Value::Bool(a == b));
        Ok(())
    }

    pub(super) fn handle_not_equal_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(Value::Bool(a != b));
        Ok(())
    }

    pub(super) fn handle_greater_than_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for comparison.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for comparison.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::Bool(val_a > val_b),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::Bool(val_a > val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::Bool(val_a > val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::Bool((val_a as f64) > val_b),
        };

        self.stack.push(result);
        Ok(())
    }

        #[allow(dead_code)]
    pub(super) fn handle_less_than_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for comparison.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for comparison.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::Bool(val_a < val_b),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::Bool(val_a < val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::Bool(val_a < val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::Bool((val_a as f64) < val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_greater_or_equal_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for comparison.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for comparison.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::Bool(val_a >= val_b),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::Bool(val_a >= val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::Bool(val_a >= val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::Bool(val_a as f64 >= val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_less_or_equal_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let num_a = value_to_numeric(&a)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'a' must be numeric for comparison.".to_string()))?;
        let num_b = value_to_numeric(&b)
            .ok_or_else(|| EngineError::TypeMismatch("Operand 'b' must be numeric for comparison.".to_string()))?;

        let result = match (num_a, num_b) {
            (Numeric::Int(val_a), Numeric::Int(val_b)) => Value::Bool(val_a <= val_b),
            (Numeric::Float(val_a), Numeric::Float(val_b)) => Value::Bool(val_a <= val_b),
            (Numeric::Float(val_a), Numeric::Int(val_b)) => Value::Bool(val_a <= val_b as f64),
            (Numeric::Int(val_a), Numeric::Float(val_b)) => Value::Bool(val_a as f64 <= val_b),
        };

        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_logical_and_operation(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(Value::Bool(a.is_truthy() && b.is_truthy()));
        Ok(())
    }

    pub(super) fn handle_logical_or_operation(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        self.stack.push(Value::Bool(a.is_truthy() || b.is_truthy()));
        Ok(())
    }

    pub(super) fn handle_logical_not_operation(&mut self) -> Result<(), EngineError> {
        let value = self.pop_stack()?;
        self.stack.push(Value::Bool(!value.is_truthy()));
        Ok(())
    }

    pub(super) fn handle_bitwise_and_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let result = match (a, b) {
            (Value::I64(x), Value::I64(y)) => Ok(Value::I64(x & y)),
            _ => return Err(EngineError::TypeMismatch("BitwiseAnd operation on non-I64 types".to_string())),
        }?;
        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_bitwise_or_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let result = match (a, b) {
            (Value::I64(x), Value::I64(y)) => Ok(Value::I64(x | y)),
            _ => return Err(EngineError::TypeMismatch("BitwiseOr operation on non-I64 types".to_string())),
        }?;
        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_bitwise_xor_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let result = match (a, b) {
            (Value::I64(x), Value::I64(y)) => Ok(Value::I64(x ^ y)),
            _ => return Err(EngineError::TypeMismatch("BitwiseXor operation on non-I64 types".to_string())),
        }?;
        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_bitwise_not_int32(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        let result = match val {
            Value::I64(x) => Value::I64(!x),
            _ => return Err(EngineError::TypeMismatch("BitwiseNot operation on non-I64 type".to_string())),
        };
        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_left_shift_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let result = match (a, b) {
            (Value::I64(x), Value::I64(y)) => Ok(Value::I64(x << y)),
            _ => return Err(EngineError::TypeMismatch("LeftShift operation on non-I64 types".to_string())),
        }?;
        self.stack.push(result);
        Ok(())
    }

    pub(super) fn handle_right_shift_int32(&mut self) -> Result<(), EngineError> {
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        let result = match (a, b) {
            (Value::I64(x), Value::I64(y)) => Ok(Value::I64(x >> y)),
            _ => return Err(EngineError::TypeMismatch("RightShift operation on non-I64 types".to_string())),
        }?;
        self.stack.push(result);
        Ok(())
    }


    pub(super) fn handle_add_generic(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        match (lhs, rhs) {
            (Value::I8(a), Value::I8(b)) => self.stack.push(Value::I8(a.wrapping_add(b))),
            (Value::I16(a), Value::I16(b)) => self.stack.push(Value::I16(a.wrapping_add(b))),
            (Value::I32(a), Value::I32(b)) => self.stack.push(Value::I32(a.wrapping_add(b))),
            (Value::I64(a), Value::I64(b)) => self.stack.push(Value::I64(a.wrapping_add(b))),
            (Value::F32(a), Value::F32(b)) => self.stack.push(Value::F32(a + b)),
            (Value::F64(a), Value::F64(b)) => self.stack.push(Value::F64(a + b)),
            _ => return Err(EngineError::TypeMismatch("Add expects numeric operands".into())),
        }
        Ok(())
    }


    pub(super) fn handle_add_int8(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I8(a), Value::I8(b)) = (lhs, rhs) {
            self.stack.push(Value::I8(a.wrapping_add(b)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I8".into()))
        }
    }

    pub(super) fn handle_add_int16(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I16(a), Value::I16(b)) = (lhs, rhs) {
            self.stack.push(Value::I16(a.wrapping_add(b)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I16".into()))
        }
    }

    pub(super) fn handle_sub_int8(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I8(a), Value::I8(b)) = (lhs, rhs) {
            self.stack.push(Value::I8(a.wrapping_sub(b)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I8".into()))
        }
    }

    pub(super) fn handle_sub_int16(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I16(a), Value::I16(b)) = (lhs, rhs) {
            self.stack.push(Value::I16(a.wrapping_sub(b)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I16".into()))
        }
    }

    pub(super) fn handle_mul_int8(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I8(a), Value::I8(b)) = (lhs, rhs) {
            self.stack.push(Value::I8(a.wrapping_mul(b)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I8".into()))
        }
    }

    pub(super) fn handle_mul_int16(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I16(a), Value::I16(b)) = (lhs, rhs) {
            self.stack.push(Value::I16(a.wrapping_mul(b)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I16".into()))
        }
    }

    pub(super) fn handle_div_int8(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I8(a), Value::I8(b)) = (lhs, rhs) {
            if b == 0 { return Err(EngineError::DivisionByZero); }
            self.stack.push(Value::I8(a / b));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I8".into()))
        }
    }

    pub(super) fn handle_div_int16(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::I16(a), Value::I16(b)) = (lhs, rhs) {
            if b == 0 { return Err(EngineError::DivisionByZero); }
            self.stack.push(Value::I16(a / b));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected I16".into()))
        }
    }

    pub(super) fn handle_div_unsigned_32(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        match (lhs, rhs) {
            (Value::I32(a), Value::I32(b)) => {
                let (ua, ub) = (a as u32, b as u32);
                if ub == 0 { return Err(EngineError::DivisionByZero); }
                self.stack.push(Value::I32((ua / ub) as i32));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected I32".into())),
        }
    }

    pub(super) fn handle_div_unsigned_64(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        match (lhs, rhs) {
            (Value::I64(a), Value::I64(b)) => {
                let (ua, ub) = (a as u64, b as u64);
                if ub == 0 { return Err(EngineError::DivisionByZero); }
                self.stack.push(Value::I64((ua / ub) as i64));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected I64".into())),
        }
    }

    pub(super) fn handle_modulo_float32(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::F32(a), Value::F32(b)) = (lhs, rhs) {
            self.stack.push(Value::F32(a % b));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected F32".into()))
        }
    }

    pub(super) fn handle_modulo_float64(&mut self) -> Result<(), EngineError> {
        let rhs = self.pop_stack()?;
        let lhs = self.pop_stack()?;
        if let (Value::F64(a), Value::F64(b)) = (lhs, rhs) {
            self.stack.push(Value::F64(a % b));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected F64".into()))
        }
    }
}
