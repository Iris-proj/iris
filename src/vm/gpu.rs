use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use crate::builder::paper::Paper;
use crate::builder::part::{
    BinaryOperationType, DecimalCalculateType, DecimalComparisonType, IntegerCalculateType,
    IntegerComparisonType, Part, Size, UnaryMathType,
};
use crate::vm::value::Value;

#[derive(Debug, Clone)]
pub struct GpuExecutionResult {
    pub return_value: Option<Value>,
    pub total_threads_executed: usize,
    pub grid_dim: (u32, u32, u32),
    pub block_dim: (u32, u32, u32),
}

pub struct GpuDevice {
    pub device_memory: HashMap<String, Vec<u8>>,
    pub max_threads_per_block: u32,
    pub vulkan: Option<crate::vm::vulkan::VulkanContext>,
}

impl std::fmt::Debug for GpuDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuDevice")
            .field("device_memory_count", &self.device_memory.len())
            .field("max_threads_per_block", &self.max_threads_per_block)
            .field("hardware_name", &self.hardware_name())
            .finish()
    }
}

impl Default for GpuDevice {
    fn default() -> Self {
        Self::new()
    }
}

impl GpuDevice {
    pub fn new() -> Self {
        let vulkan = crate::vm::vulkan::VulkanContext::new();
        Self {
            device_memory: HashMap::new(),
            max_threads_per_block: 1024,
            vulkan,
        }
    }

    pub fn new_software() -> Self {
        Self {
            device_memory: HashMap::new(),
            max_threads_per_block: 1024,
            vulkan: None,
        }
    }

    pub fn is_hardware(&self) -> bool {
        self.vulkan.is_some()
    }

    pub fn hardware_name(&self) -> Option<&str> {
        self.vulkan.as_ref().map(|v| v.device_name.as_str())
    }

    pub fn device_alloc(&mut self, name: impl Into<String>, size_bytes: usize) {
        self.device_memory.insert(name.into(), vec![0u8; size_bytes]);
    }

    pub fn copy_to_device(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        let buf = self
            .device_memory
            .get_mut(name)
            .ok_or_else(|| format!("GPU device memory '{}' not found", name))?;
        if buf.len() < data.len() {
            buf.resize(data.len(), 0);
        }
        buf[..data.len()].copy_from_slice(data);
        Ok(())
    }

    pub fn copy_from_device(&self, name: &str) -> Result<Vec<u8>, String> {
        self.device_memory
            .get(name)
            .cloned()
            .ok_or_else(|| format!("GPU device memory '{}' not found", name))
    }

    pub fn launch_kernel(
        &mut self,
        paper: &Paper,
        grid_dim: (u32, u32, u32),
        block_dim: (u32, u32, u32),
    ) -> Result<GpuExecutionResult, String> {
        let total_blocks = (grid_dim.0 * grid_dim.1 * grid_dim.2) as usize;
        let threads_per_block = (block_dim.0 * block_dim.1 * block_dim.2) as usize;
        let total_threads = total_blocks * threads_per_block;

        let mut last_return: Option<Value> = None;

        for block_idx in 0..total_blocks {
            for thread_idx in 0..threads_per_block {
                let global_thread_id = block_idx * threads_per_block + thread_idx;
                let res = self.execute_single_thread(
                    &paper.parts,
                    global_thread_id,
                    thread_idx,
                    block_idx,
                    grid_dim,
                    block_dim,
                )?;
                if res.is_some() {
                    last_return = res;
                }
            }
        }

        Ok(GpuExecutionResult {
            return_value: last_return,
            total_threads_executed: total_threads,
            grid_dim,
            block_dim,
        })
    }

    pub fn execute_paper(&mut self, paper: &Paper) -> Result<GpuExecutionResult, String> {

        if let Some(ref mut vk) = self.vulkan {
            let mut grid = (1, 1, 1);
            let mut block = (1, 1, 1);
            for part in &paper.parts {
                if let Part::KernelLaunch { grid_dim, block_dim, .. } = part {
                    grid = *grid_dim;
                    block = *block_dim;
                    break;
                }
            }
            if let Ok(res) = vk.execute_paper(paper, grid, block) {
                return Ok(res);
            }
        }

        let mut launched = false;
        let mut last_res = GpuExecutionResult {
            return_value: None,
            total_threads_executed: 1,
            grid_dim: (1, 1, 1),
            block_dim: (1, 1, 1),
        };

        for part in &paper.parts {
            match part {
                Part::DeviceMemoryAlloc(name, size) => {
                    self.device_alloc(name.clone(), *size as usize);
                }
                Part::CopyToDevice(name) => {
                    if !self.device_memory.contains_key(name) {
                        return Err(format!("CopyToDevice: GPU device memory '{}' not allocated", name));
                    }
                }
                Part::CopyFromDevice(name) => {
                    if !self.device_memory.contains_key(name) {
                        return Err(format!("CopyFromDevice: GPU device memory '{}' not allocated", name));
                    }
                }
                Part::KernelLaunch {
                    grid_dim,
                    block_dim,
                    body,
                    ..
                } => {
                    let sub_paper = Paper::new("GpuKernel", body.clone());
                    last_res = self.launch_kernel(&sub_paper, *grid_dim, *block_dim)?;
                    launched = true;
                }
                _ => {}
            }
        }

        if !launched {

            last_res = self.launch_kernel(paper, (1, 1, 1), (1, 1, 1))?;
        }

        Ok(last_res)
    }

    fn execute_single_thread(
        &mut self,
        parts: &[Part],
        global_thread_id: usize,
        thread_idx: usize,
        block_idx: usize,
        _grid_dim: (u32, u32, u32),
        _block_dim: (u32, u32, u32),
    ) -> Result<Option<Value>, String> {
        let mut stack: Vec<Value> = Vec::new();
        let mut vector_stack: Vec<Vec<f64>> = Vec::new();
        let mut locals: HashMap<String, Value> = HashMap::new();

        locals.insert("global_id".to_string(), Value::I64(global_thread_id as i64));
        locals.insert("thread_idx".to_string(), Value::I64(thread_idx as i64));
        locals.insert("block_idx".to_string(), Value::I64(block_idx as i64));

        let mut ip = 0;
        let mut labels: HashMap<String, usize> = HashMap::new();

        for (idx, part) in parts.iter().enumerate() {
            if let Part::Label(name) = part {
                labels.insert(name.clone(), idx);
            }
        }

        while ip < parts.len() {
            let part = &parts[ip];
            ip += 1;

            match part {
                Part::Nop | Part::Label(_) => {}
                Part::Halt => break,
                Part::Bool(b) => stack.push(Value::Bool(*b)),
                Part::String(s) => stack.push(Value::Str(std::rc::Rc::new(s.clone()))),
                Part::PushNull => stack.push(Value::Null),
                Part::Pop => {
                    stack.pop();
                }
                Part::Dup => {
                    if let Some(top) = stack.last().cloned() {
                        stack.push(top);
                    }
                }
                Part::Swap => {
                    let len = stack.len();
                    if len >= 2 {
                        stack.swap(len - 1, len - 2);
                    }
                }
                Part::RotateThree => {
                    let len = stack.len();
                    if len >= 3 {
                        let c = stack.pop().unwrap();
                        let b = stack.pop().unwrap();
                        let a = stack.pop().unwrap();
                        stack.push(b);
                        stack.push(c);
                        stack.push(a);
                    }
                }
                Part::Integer(size, val, _) => match size {
                    Size::S8 => stack.push(Value::I8(*val as i8)),
                    Size::S16 => stack.push(Value::I16(*val as i16)),
                    Size::S32 => stack.push(Value::I32(*val as i32)),
                    Size::S64 => stack.push(Value::I64(*val as i64)),
                    Size::S128 => stack.push(Value::I128(*val as i128)),
                },
                Part::Decimal(size, val) => match size {
                    Size::S32 => stack.push(Value::F32(*val as f32)),
                    _ => stack.push(Value::F64(*val)),
                },
                Part::CalculateInteger(size, op) => {
                    let rhs = stack.pop().ok_or("GPU stack underflow")?;
                    let lhs = stack.pop().ok_or("GPU stack underflow")?;
                    let to_i64 = |v: &Value| match v {
                        Value::I8(n) => Some(*n as i64),
                        Value::I16(n) => Some(*n as i64),
                        Value::I32(n) => Some(*n as i64),
                        Value::I64(n) => Some(*n),
                        Value::U8(n) => Some(*n as i64),
                        Value::U16(n) => Some(*n as i64),
                        Value::U32(n) => Some(*n as i64),
                        Value::U64(n) => Some(*n as i64),
                        _ => None,
                    };
                    let res = if let (Some(a), Some(b)) = (to_i64(&lhs), to_i64(&rhs)) {
                        let computed = match op {
                            IntegerCalculateType::Add => a.wrapping_add(b),
                            IntegerCalculateType::Sub => a.wrapping_sub(b),
                            IntegerCalculateType::Mul => a.wrapping_mul(b),
                            IntegerCalculateType::Div(false) => {
                                if b == 0 { 0 } else { a / b }
                            }
                            IntegerCalculateType::Div(true) => {
                                let (ua, ub) = (a as u64, b as u64);
                                if ub == 0 { 0 } else { (ua / ub) as i64 }
                            }
                            IntegerCalculateType::Rem(_) => {
                                if b == 0 { 0 } else { a % b }
                            }
                        };
                        match size {
                            Size::S64 => Value::I64(computed),
                            _ => Value::I32(computed as i32),
                        }
                    } else {
                        match size {
                            Size::S64 => Value::I64(0),
                            _ => Value::I32(0),
                        }
                    };
                    stack.push(res);
                }
                Part::CalculateDecimal(_size, op) => {
                    let rhs = stack.pop().ok_or("GPU stack underflow")?;
                    let lhs = stack.pop().ok_or("GPU stack underflow")?;
                    let res = match (lhs, rhs) {
                        (Value::F32(a), Value::F32(b)) => match op {
                            DecimalCalculateType::Add => Value::F32(a + b),
                            DecimalCalculateType::Sub => Value::F32(a - b),
                            DecimalCalculateType::Mul => Value::F32(a * b),
                            DecimalCalculateType::Div => Value::F32(a / b),
                            DecimalCalculateType::Rem => Value::F32(a % b),
                        },
                        (Value::F64(a), Value::F64(b)) => match op {
                            DecimalCalculateType::Add => Value::F64(a + b),
                            DecimalCalculateType::Sub => Value::F64(a - b),
                            DecimalCalculateType::Mul => Value::F64(a * b),
                            DecimalCalculateType::Div => Value::F64(a / b),
                            DecimalCalculateType::Rem => Value::F64(a % b),
                        },
                        _ => Value::F64(0.0),
                    };
                    stack.push(res);
                }
                Part::DecimalNegative => {
                    if let Some(val) = stack.pop() {
                        match val {
                            Value::F32(f) => stack.push(Value::F32(-f)),
                            Value::F64(f) => stack.push(Value::F64(-f)),
                            _ => stack.push(val),
                        }
                    }
                }
                Part::ComparisonInteger(op, _unsigned, _) => {
                    let rhs = stack.pop().ok_or("GPU stack underflow")?;
                    let lhs = stack.pop().ok_or("GPU stack underflow")?;
                    let cmp = match (lhs, rhs) {
                        (Value::I32(a), Value::I32(b)) => match op {
                            IntegerComparisonType::Equal => a == b,
                            IntegerComparisonType::NotEqual => a != b,
                            IntegerComparisonType::Greater => a > b,
                            IntegerComparisonType::GreaterEqual => a >= b,
                            IntegerComparisonType::Less => a < b,
                            IntegerComparisonType::LessEqual => a <= b,
                        },
                        (Value::I64(a), Value::I64(b)) => match op {
                            IntegerComparisonType::Equal => a == b,
                            IntegerComparisonType::NotEqual => a != b,
                            IntegerComparisonType::Greater => a > b,
                            IntegerComparisonType::GreaterEqual => a >= b,
                            IntegerComparisonType::Less => a < b,
                            IntegerComparisonType::LessEqual => a <= b,
                        },
                        _ => false,
                    };
                    stack.push(Value::Bool(cmp));
                }
                Part::ComparisonDecimal(op, _) => {
                    let rhs = stack.pop().ok_or("GPU stack underflow")?;
                    let lhs = stack.pop().ok_or("GPU stack underflow")?;
                    let cmp = match (lhs, rhs) {
                        (Value::F32(a), Value::F32(b)) => match op {
                            DecimalComparisonType::Equal => a == b,
                            DecimalComparisonType::NotEqual => a != b,
                            DecimalComparisonType::Greater => a > b,
                            DecimalComparisonType::GreaterEqual => a >= b,
                            DecimalComparisonType::Less => a < b,
                            DecimalComparisonType::LessEqual => a <= b,
                        },
                        (Value::F64(a), Value::F64(b)) => match op {
                            DecimalComparisonType::Equal => a == b,
                            DecimalComparisonType::NotEqual => a != b,
                            DecimalComparisonType::Greater => a > b,
                            DecimalComparisonType::GreaterEqual => a >= b,
                            DecimalComparisonType::Less => a < b,
                            DecimalComparisonType::LessEqual => a <= b,
                        },
                        _ => false,
                    };
                    stack.push(Value::Bool(cmp));
                }
                Part::BinaryOperation(op) => {
                    let rhs = stack.pop().ok_or("GPU stack underflow")?;
                    let lhs = stack.pop().ok_or("GPU stack underflow")?;
                    let res = match (lhs, rhs) {
                        (Value::I32(a), Value::I32(b)) => match op {
                            BinaryOperationType::LShift => Value::I32(a << (b & 31)),
                            BinaryOperationType::RShift(false) => Value::I32((a as u32 >> (b & 31)) as i32),
                            BinaryOperationType::RShift(true) => Value::I32(a >> (b & 31)),
                            BinaryOperationType::And => Value::I32(a & b),
                            BinaryOperationType::Or => Value::I32(a | b),
                            BinaryOperationType::Xor => Value::I32(a ^ b),
                        },
                        (Value::I64(a), Value::I64(b)) => match op {
                            BinaryOperationType::LShift => Value::I64(a << (b & 63)),
                            BinaryOperationType::RShift(false) => Value::I64((a as u64 >> (b & 63)) as i64),
                            BinaryOperationType::RShift(true) => Value::I64(a >> (b & 63)),
                            BinaryOperationType::And => Value::I64(a & b),
                            BinaryOperationType::Or => Value::I64(a | b),
                            BinaryOperationType::Xor => Value::I64(a ^ b),
                        },
                        _ => Value::I32(0),
                    };
                    stack.push(res);
                }
                Part::BitwiseNot(_) => {
                    if let Some(val) = stack.pop() {
                        match val {
                            Value::I32(i) => stack.push(Value::I32(!i)),
                            Value::I64(i) => stack.push(Value::I64(!i)),
                            _ => stack.push(val),
                        }
                    }
                }
                Part::FusedMultiplyAdd(_) => {
                    let c = stack.pop().ok_or("GPU stack underflow")?;
                    let b = stack.pop().ok_or("GPU stack underflow")?;
                    let a = stack.pop().ok_or("GPU stack underflow")?;
                    match (a, b, c) {
                        (Value::F32(va), Value::F32(vb), Value::F32(vc)) => {
                            stack.push(Value::F32(va.mul_add(vb, vc)));
                        }
                        (Value::F64(va), Value::F64(vb), Value::F64(vc)) => {
                            stack.push(Value::F64(va.mul_add(vb, vc)));
                        }
                        _ => stack.push(Value::F64(0.0)),
                    }
                }
                Part::UnaryMath(_size, math_type) => {
                    let val = stack.pop().ok_or("GPU stack underflow")?;
                    match math_type {
                        UnaryMathType::Abs => match val {
                            Value::I32(i) => stack.push(Value::I32(i.abs())),
                            Value::I64(i) => stack.push(Value::I64(i.abs())),
                            Value::F32(f) => stack.push(Value::F32(f.abs())),
                            Value::F64(f) => stack.push(Value::F64(f.abs())),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Sqrt => match val {
                            Value::F32(f) => stack.push(Value::F32(f.sqrt())),
                            Value::F64(f) => stack.push(Value::F64(f.sqrt())),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Increment => match val {
                            Value::I32(i) => stack.push(Value::I32(i + 1)),
                            Value::I64(i) => stack.push(Value::I64(i + 1)),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Decrement => match val {
                            Value::I32(i) => stack.push(Value::I32(i - 1)),
                            Value::I64(i) => stack.push(Value::I64(i - 1)),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Negate => match val {
                            Value::I32(i) => stack.push(Value::I32(-i)),
                            Value::I64(i) => stack.push(Value::I64(-i)),
                            Value::F32(f) => stack.push(Value::F32(-f)),
                            Value::F64(f) => stack.push(Value::F64(-f)),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Floor => match val {
                            Value::F32(f) => stack.push(Value::F32(f.floor())),
                            Value::F64(f) => stack.push(Value::F64(f.floor())),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Ceil => match val {
                            Value::F32(f) => stack.push(Value::F32(f.ceil())),
                            Value::F64(f) => stack.push(Value::F64(f.ceil())),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Round => match val {
                            Value::F32(f) => stack.push(Value::F32(f.round())),
                            Value::F64(f) => stack.push(Value::F64(f.round())),
                            _ => stack.push(val),
                        },
                        UnaryMathType::Truncate => match val {
                            Value::F32(f) => stack.push(Value::F32(f.trunc())),
                            Value::F64(f) => stack.push(Value::F64(f.trunc())),
                            _ => stack.push(val),
                        },
                    }
                }
                Part::ReturnInteger => {
                    return Ok(stack.pop());
                }
                Part::ReturnVoid => {
                    return Ok(None);
                }
                Part::PushLocal(name) => {
                    let val = locals.get(name).cloned().unwrap_or(Value::Null);
                    stack.push(val);
                }
                Part::StoreLocal(name) => {
                    if let Some(val) = stack.pop() {
                        locals.insert(name.clone(), val);
                    }
                }
                Part::Jump(label) => {
                    if let Some(target) = labels.get(label) {
                        ip = *target;
                    }
                }
                Part::JumpIfTrue(label) => {
                    let cond = stack.pop().map_or(false, |v| v.is_truthy());
                    if cond {
                        if let Some(target) = labels.get(label) {
                            ip = *target;
                        }
                    }
                }
                Part::JumpIfFalse(label) => {
                    let cond = stack.pop().map_or(false, |v| v.is_truthy());
                    if !cond {
                        if let Some(target) = labels.get(label) {
                            ip = *target;
                        }
                    }
                }

                Part::AllocStackStruct(_name) | Part::AllocStruct(_name) => {
                    stack.push(Value::RawMemory(Rc::new(RefCell::new(vec![0u8; 64]))));
                }
                Part::SetStructField { offset, size, .. } => {
                    let val = stack.pop().ok_or("GPU struct underflow")?;
                    let target = stack.last().ok_or("GPU struct underflow")?;
                    if let Value::RawMemory(mem) = target {
                        let mut bytes = mem.borrow_mut();
                        let sz = *size as usize / 8;
                        if bytes.len() < offset + sz {
                            bytes.resize(offset + sz, 0);
                        }
                        match val {
                            Value::I32(v) => {
                                bytes[*offset..*offset + 4].copy_from_slice(&v.to_le_bytes());
                            }
                            Value::I64(v) => {
                                bytes[*offset..*offset + 8].copy_from_slice(&v.to_le_bytes());
                            }
                            Value::F32(v) => {
                                bytes[*offset..*offset + 4].copy_from_slice(&v.to_le_bytes());
                            }
                            Value::F64(v) => {
                                bytes[*offset..*offset + 8].copy_from_slice(&v.to_le_bytes());
                            }
                            _ => {}
                        }
                    }
                }
                Part::GetStructField { offset, size, .. } => {
                    let target = stack.pop().ok_or("GPU struct underflow")?;
                    if let Value::RawMemory(mem) = target {
                        let bytes = mem.borrow();
                        match size {
                            Size::S32 => {
                                let slice = &bytes[*offset..*offset + 4];
                                let v = i32::from_le_bytes(slice.try_into().unwrap());
                                stack.push(Value::I32(v));
                            }
                            Size::S64 => {
                                let slice = &bytes[*offset..*offset + 8];
                                let v = i64::from_le_bytes(slice.try_into().unwrap());
                                stack.push(Value::I64(v));
                            }
                            _ => stack.push(Value::I32(0)),
                        }
                    }
                }
                Part::GetStructFieldPtr { offset, .. } => {
                    stack.push(Value::Pointer(*offset));
                }
                Part::DeviceMemoryAlloc(name, size) => {
                    self.device_alloc(name.clone(), *size as usize);
                }
                Part::Print => {
                    if let Some(top) = stack.pop() {
                        print_vm_value(&top);
                    }
                }
                Part::SpawnDetached(name) => {
                    if let Some(paper) = crate::vm::pool::get_global_paper(name) {
                        crate::vm::pool::IrisThreadPool::global().spawn(move || {
                            let mut vm = crate::vm::engine::IrisEngine::new();
                            let _ = paper.run_vm(&mut vm);
                        });
                    }
                }
                Part::MemCopy { size } => {
                    if stack.len() >= 2 {
                        let src_val = stack.pop().unwrap();
                        let dest_val = stack.pop().unwrap();
                        if let (Value::RawMemory(dst), Value::RawMemory(src)) = (&dest_val, &src_val) {
                            let mut dst_b = dst.borrow_mut();
                            let src_b = src.borrow();
                            let len = (*size).min(dst_b.len()).min(src_b.len());
                            dst_b[..len].copy_from_slice(&src_b[..len]);
                        }
                    }
                }
                Part::MemSet { value, size } => {
                    if let Some(Value::RawMemory(dst)) = stack.pop() {
                        let mut dst_b = dst.borrow_mut();
                        let len = (*size).min(dst_b.len());
                        dst_b[..len].fill(*value);
                    }
                }
                Part::Bitcast(..) => {
                    if let Some(val) = stack.pop() {
                        match val {
                            Value::F32(f) => stack.push(Value::I32(f.to_bits() as i32)),
                            Value::F64(f) => stack.push(Value::I64(f.to_bits() as i64)),
                            Value::I32(i) => stack.push(Value::F32(f32::from_bits(i as u32))),
                            Value::I64(i) => stack.push(Value::F64(f64::from_bits(i as u64))),
                            _ => stack.push(val),
                        }
                    }
                }
                Part::DataStackAlloc { size, .. } => {
                    let mem = Rc::new(RefCell::new(vec![0u8; *size]));
                    stack.push(Value::RawMemory(mem));
                }
                Part::DataStackPush { .. } => {}
                Part::DataStackPop { .. } => {}
                Part::BufferAppend { .. } => {
                    if let Some(val) = stack.pop() {
                        if let Some(Value::RawMemory(mem)) = stack.last() {
                            let mut bytes = mem.borrow_mut();
                            match val {
                                Value::I8(v) => bytes.push(v as u8),
                                Value::I16(v) => bytes.extend_from_slice(&v.to_le_bytes()),
                                Value::I32(v) => bytes.extend_from_slice(&v.to_le_bytes()),
                                Value::I64(v) => bytes.extend_from_slice(&v.to_le_bytes()),
                                Value::F32(v) => bytes.extend_from_slice(&v.to_le_bytes()),
                                Value::F64(v) => bytes.extend_from_slice(&v.to_le_bytes()),
                                _ => {}
                            }
                        }
                    }
                }
                Part::BufferGet { size } => {
                    if stack.len() >= 2 {
                        let idx_val = stack.pop().unwrap();
                        let buf_val = stack.pop().unwrap();
                        let idx = match idx_val {
                            Value::I32(i) => i as usize,
                            Value::I64(i) => i as usize,
                            _ => 0,
                        };
                        if let Value::RawMemory(mem) = buf_val {
                            let bytes = mem.borrow();
                            let elem_size = match size {
                                Size::S8 => 1,
                                Size::S16 => 2,
                                Size::S32 => 4,
                                _ => 8,
                            };
                            let offset = idx * elem_size;
                            if offset + elem_size <= bytes.len() {
                                let slice = &bytes[offset..offset + elem_size];
                                match size {
                                    Size::S8 => stack.push(Value::I8(slice[0] as i8)),
                                    Size::S16 => stack.push(Value::I16(i16::from_le_bytes(slice.try_into().unwrap()))),
                                    Size::S32 => stack.push(Value::I32(i32::from_le_bytes(slice.try_into().unwrap()))),
                                    _ => stack.push(Value::I64(i64::from_le_bytes(slice.try_into().unwrap()))),
                                }
                            } else {
                                stack.push(Value::I32(0));
                            }
                        }
                    }
                }
                Part::BufferSet { size } => {
                    if stack.len() >= 3 {
                        let val = stack.pop().unwrap();
                        let idx_val = stack.pop().unwrap();
                        let buf_val = stack.pop().unwrap();
                        let idx = match idx_val {
                            Value::I32(i) => i as usize,
                            Value::I64(i) => i as usize,
                            _ => 0,
                        };
                        if let Value::RawMemory(mem) = buf_val {
                            let mut bytes = mem.borrow_mut();
                            let elem_size = match size {
                                Size::S8 => 1,
                                Size::S16 => 2,
                                Size::S32 => 4,
                                _ => 8,
                            };
                            let offset = idx * elem_size;
                            if bytes.len() < offset + elem_size {
                                bytes.resize(offset + elem_size, 0);
                            }
                            match val {
                                Value::I8(v) => bytes[offset] = v as u8,
                                Value::I16(v) => bytes[offset..offset+2].copy_from_slice(&v.to_le_bytes()),
                                Value::I32(v) => bytes[offset..offset+4].copy_from_slice(&v.to_le_bytes()),
                                Value::I64(v) => bytes[offset..offset+8].copy_from_slice(&v.to_le_bytes()),
                                Value::F32(v) => bytes[offset..offset+4].copy_from_slice(&v.to_le_bytes()),
                                Value::F64(v) => bytes[offset..offset+8].copy_from_slice(&v.to_le_bytes()),
                                _ => {}
                            }
                        }
                    }
                }
                Part::BufferLen { .. } => {
                    if let Some(Value::RawMemory(mem)) = stack.last() {
                        let len = mem.borrow().len();
                        stack.push(Value::I64(len as i64));
                    } else {
                        stack.push(Value::I64(0));
                    }
                }
                Part::VectorLoad { size, lanes } => {
                    let target = stack.pop();
                    let mut vec = Vec::with_capacity(*lanes as usize);
                    let elem_size = match size { Size::S8 => 1, Size::S16 => 2, Size::S32 => 4, _ => 8 };
                    if let Some(Value::RawMemory(mem)) = target {
                        let bytes = mem.borrow();
                        for l in 0..(*lanes as usize) {
                            let off = l * elem_size;
                            if off + elem_size <= bytes.len() {
                                let v = match size {
                                    Size::S8 => bytes[off] as f64,
                                    Size::S16 => i16::from_le_bytes(bytes[off..off+2].try_into().unwrap()) as f64,
                                    Size::S32 => f32::from_le_bytes(bytes[off..off+4].try_into().unwrap()) as f64,
                                    _ => f64::from_le_bytes(bytes[off..off+8].try_into().unwrap()),
                                };
                                vec.push(v);
                            } else {
                                vec.push(0.0);
                            }
                        }
                    } else {
                        vec.resize(*lanes as usize, 0.0);
                    }
                    vector_stack.push(vec);
                }
                Part::VectorStore { size, lanes } => {
                    if let (Some(vec), Some(Value::RawMemory(mem))) = (vector_stack.pop(), stack.pop()) {
                        let mut bytes = mem.borrow_mut();
                        let elem_size = match size { Size::S8 => 1, Size::S16 => 2, Size::S32 => 4, _ => 8 };
                        if bytes.len() < (*lanes as usize) * elem_size {
                            bytes.resize((*lanes as usize) * elem_size, 0);
                        }
                        for (l, &val) in vec.iter().enumerate() {
                            let off = l * elem_size;
                            match size {
                                Size::S8 => bytes[off] = val as u8,
                                Size::S16 => bytes[off..off+2].copy_from_slice(&(val as i16).to_le_bytes()),
                                Size::S32 => bytes[off..off+4].copy_from_slice(&(val as f32).to_le_bytes()),
                                _ => bytes[off..off+8].copy_from_slice(&val.to_le_bytes()),
                            }
                        }
                    }
                }
                Part::VectorOp { lanes, op, .. } => {
                    use crate::builder::part::VectorOpType;
                    if *op == VectorOpType::Fma {
                        if vector_stack.len() >= 3 {
                            let c = vector_stack.pop().unwrap();
                            let b = vector_stack.pop().unwrap();
                            let a = vector_stack.pop().unwrap();
                            let mut res = Vec::with_capacity(*lanes as usize);
                            for l in 0..(*lanes as usize) {
                                let va = a.get(l).copied().unwrap_or(0.0);
                                let vb = b.get(l).copied().unwrap_or(0.0);
                                let vc = c.get(l).copied().unwrap_or(0.0);
                                res.push(va * vb + vc);
                            }
                            vector_stack.push(res);
                        }
                    } else if vector_stack.len() >= 2 {
                        let b = vector_stack.pop().unwrap();
                        let a = vector_stack.pop().unwrap();
                        let mut res = Vec::with_capacity(*lanes as usize);
                        for l in 0..(*lanes as usize) {
                            let va = a.get(l).copied().unwrap_or(0.0);
                            let vb = b.get(l).copied().unwrap_or(0.0);
                            let r = match op {
                                VectorOpType::Add => va + vb,
                                VectorOpType::Sub => va - vb,
                                VectorOpType::Mul => va * vb,
                                VectorOpType::Div => if vb != 0.0 { va / vb } else { 0.0 },
                                VectorOpType::Min => va.min(vb),
                                VectorOpType::Max => va.max(vb),
                                VectorOpType::Dot => va * vb,
                                _ => va + vb,
                            };
                            res.push(r);
                        }
                        if *op == VectorOpType::Dot {
                            let sum: f64 = res.iter().sum();
                            let dot_vec = vec![sum; *lanes as usize];
                            vector_stack.push(dot_vec);
                        } else {
                            vector_stack.push(res);
                        }
                    }
                }
                Part::WorkgroupBarrier => {}
                Part::AllocSharedMemory { size, .. } => {
                    let mem = Rc::new(RefCell::new(vec![0u8; *size]));
                    stack.push(Value::RawMemory(mem));
                }
                Part::DeviceHeapAlloc { bytes } => {
                    let mem = Rc::new(RefCell::new(vec![0u8; *bytes]));
                    stack.push(Value::RawMemory(mem));
                }
                Part::RegionEnter(_) | Part::RegionExit(_) | Part::AtomicFence(_) => {}
                Part::RegionAlloc { size, .. } => {
                    let mem = Rc::new(RefCell::new(vec![0u8; (*size as usize).max(16)]));
                    stack.push(Value::RawMemory(mem));
                }
                Part::OwnAlloc { .. } | Part::OwnReuse => {
                    let bytes = match stack.last().and_then(encode_own_scalar) {
                        Some(encoded) => {
                            stack.pop();
                            encoded
                        }
                        None => vec![0u8; 64],
                    };
                    let mem = Rc::new(RefCell::new(bytes));
                    stack.push(Value::RawMemory(mem));
                }
                Part::OwnDup | Part::WeakRef => {
                    if let Some(v) = stack.last().cloned() {
                        stack.push(v);
                    }
                }
                Part::OwnDrop => {
                    let _ = stack.pop();
                }
                Part::WeakLoad => {}
                Part::AtomicLoad { .. } | Part::AtomicStore { .. } => {
                    return Err("AtomicLoad/AtomicStore are not supported in GPU software fallback".to_string());
                }
                _ => {}
            }
        }

        Ok(stack.pop())
    }
}

pub(crate) fn encode_own_scalar(val: &Value) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(9);
    match val {
        Value::I8(v) => {
            out.push(1);
            out.push(*v as u8);
        }
        Value::I16(v) => {
            out.push(2);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::I32(v) => {
            out.push(3);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::I64(v) => {
            out.push(4);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::I128(v) => {
            out.push(5);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::U8(v) => {
            out.push(6);
            out.push(*v);
        }
        Value::U16(v) => {
            out.push(7);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::U32(v) => {
            out.push(8);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::U64(v) => {
            out.push(9);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::U128(v) => {
            out.push(10);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::F32(v) => {
            out.push(11);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::F64(v) => {
            out.push(12);
            out.extend_from_slice(&v.to_le_bytes());
        }
        Value::Bool(v) => {
            out.push(13);
            out.push(*v as u8);
        }
        Value::Null => {
            out.push(14);
        }
        _ => return None,
    }
    Some(out)
}

pub(crate) fn decode_own_scalar(bytes: &[u8]) -> Option<Value> {
    match (bytes.first().copied()?, &bytes[1..]) {
        (1, [b]) => Some(Value::I8(*b as i8)),
        (2, b) if b.len() == 2 => Some(Value::I16(i16::from_le_bytes([b[0], b[1]]))),
        (3, b) if b.len() == 4 => Some(Value::I32(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))),
        (4, b) if b.len() == 8 => {
            let mut a = [0u8; 8];
            a.copy_from_slice(b);
            Some(Value::I64(i64::from_le_bytes(a)))
        }
        (5, b) if b.len() == 16 => {
            let mut a = [0u8; 16];
            a.copy_from_slice(b);
            Some(Value::I128(i128::from_le_bytes(a)))
        }
        (6, [b]) => Some(Value::U8(*b)),
        (7, b) if b.len() == 2 => Some(Value::U16(u16::from_le_bytes([b[0], b[1]]))),
        (8, b) if b.len() == 4 => Some(Value::U32(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))),
        (9, b) if b.len() == 8 => {
            let mut a = [0u8; 8];
            a.copy_from_slice(b);
            Some(Value::U64(u64::from_le_bytes(a)))
        }
        (10, b) if b.len() == 16 => {
            let mut a = [0u8; 16];
            a.copy_from_slice(b);
            Some(Value::U128(u128::from_le_bytes(a)))
        }
        (11, b) if b.len() == 4 => Some(Value::F32(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))),
        (12, b) if b.len() == 8 => {
            let mut a = [0u8; 8];
            a.copy_from_slice(b);
            Some(Value::F64(f64::from_le_bytes(a)))
        }
        (13, [b]) => Some(Value::Bool(*b != 0)),
        (14, []) => Some(Value::Null),
        _ => None,
    }
}

pub(crate) fn print_vm_value(val: &Value) {
    match val {
        Value::Str(s) => println!("{}", s),
        Value::SmallStr { len, data } => {
            if let Ok(s) = std::str::from_utf8(&data[..*len as usize]) {
                println!("{}", s);
            } else {
                println!("{:?}", val);
            }
        }
        Value::Bool(v) => println!("{}", v),
        Value::I8(v) => println!("{}", v),
        Value::I16(v) => println!("{}", v),
        Value::I32(v) => println!("{}", v),
        Value::I64(v) => println!("{}", v),
        Value::I128(v) => println!("{}", v),
        Value::U8(v) => println!("{}", v),
        Value::U16(v) => println!("{}", v),
        Value::U32(v) => println!("{}", v),
        Value::U64(v) => println!("{}", v),
        Value::U128(v) => println!("{}", v),
        Value::F32(v) => println!("{}", v),
        Value::F64(v) => println!("{}", v),
        Value::Null => println!("none"),
        Value::RawMemory(mem) => {
            if let Some(inner) = decode_own_scalar(&mem.borrow()) {
                print_vm_value(&inner);
            } else {
                println!("{:?}", val);
            }
        }
        _ => println!("{:?}", val),
    }
}
