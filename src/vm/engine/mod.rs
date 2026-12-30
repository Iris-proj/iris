mod readers;
mod dispatch;
mod ops_stack;
mod ops_control;
mod ops_math;
mod ops_compare;
mod ops_object;

use crate::vm::{object::{Instance, Class}, opcode::OpCode, value::Value, function::Function};
use std::{rc::Rc, collections::HashMap, cell::RefCell, error::Error, fmt};

#[derive(Debug)]
pub enum EngineError {
    StackUnderflow,
    TypeMismatch(String),
    UndefinedVariable(String),
    UndefinedProperty(usize),
    MethodNotFound(usize),
    NonCallableValue,
    NonObjectValue,
    NonClassValue,
    NonStringKey,
    IndexOutOfBounds,
    DivisionByZero,
    UnknownOpCode,
    InvalidOperand(String),
    UnhandledException(Value),
    NoActiveCallFrame,
    NoTryFrame,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EngineError::StackUnderflow => write!(f, "Stack underflow"),
            EngineError::TypeMismatch(msg) => write!(f, "Type mismatch: {}", msg),
            EngineError::UndefinedVariable(name) => write!(f, "Undefined variable: '{}'", name),
            EngineError::UndefinedProperty(name) => write!(f, "Undefined property: '{}'", name),
            EngineError::MethodNotFound(name) => write!(f, "Method '{}' not found", name),
            EngineError::NonCallableValue => write!(f, "Attempted to call a non-callable value"),
            EngineError::NonObjectValue => write!(f, "Attempted operation on a non-object value"),
            EngineError::NonClassValue => write!(f, "Expected a Class value"),
            EngineError::NonStringKey => write!(f, "Map keys must be strings"),
            EngineError::IndexOutOfBounds => write!(f, "Array index out of bounds"),
            EngineError::DivisionByZero => write!(f, "Division by zero"),
            EngineError::UnknownOpCode => write!(f, "Unknown opcode encountered"),
            EngineError::InvalidOperand(msg) => write!(f, "Invalid operand: {}", msg),
            EngineError::UnhandledException(val) => write!(f, "Unhandled exception: {:?}", val),
            EngineError::NoActiveCallFrame => write!(f, "No active call frame"),
            EngineError::NoTryFrame => write!(f, "No try frame to end"),
        }
    }
}

impl Error for EngineError {}

#[derive(Debug, Clone, Copy)]
enum Numeric {
    Int(i64),
    Float(f64),
}

fn value_to_numeric(value: &Value) -> Option<Numeric> {
    match value {
        Value::I8(v) => Some(Numeric::Int(*v as i64)),
        Value::I16(v) => Some(Numeric::Int(*v as i64)),
        Value::I32(v) => Some(Numeric::Int(*v as i64)),
        Value::I64(v) => Some(Numeric::Int(*v)),
        Value::U8(v) => Some(Numeric::Int(*v as i64)),
        Value::U16(v) => Some(Numeric::Int(*v as i64)),
        Value::U32(v) => Some(Numeric::Int(*v as i64)),
        Value::U64(v) => Some(Numeric::Int(*v as i64)),
        Value::I128(v) => Some(Numeric::Int(*v as i64)),
        Value::U128(v) => Some(Numeric::Int(*v as i64)),
        Value::F32(v) => Some(Numeric::Float(*v as f64)),
        Value::F64(v) => Some(Numeric::Float(*v)),
        _ => None,
    }
}

pub const DATA_STACK_RESERVE_BYTES: usize = 256 * 1024 * 1024;

pub struct MmapStack {
    ptr: *mut u8,
    len: usize,
    #[cfg(not(unix))]
    _backing: Vec<u8>,
}

impl MmapStack {
    pub fn new(reserve_bytes: usize) -> Self {
        #[cfg(unix)]
        unsafe {
            let ptr = libc::mmap(
                std::ptr::null_mut(),
                reserve_bytes,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE,
                -1,
                0,
            );
            if ptr == libc::MAP_FAILED {
                panic!("mmap failed while reserving {reserve_bytes} bytes for Iris data stack");
            }
            Self {
                ptr: ptr as *mut u8,
                len: reserve_bytes,
            }
        }
        #[cfg(not(unix))]
        {
            let mut backing = vec![0u8; reserve_bytes];
            let ptr = backing.as_mut_ptr();
            Self {
                ptr,
                len: reserve_bytes,
                _backing: backing,
            }
        }
    }

    pub fn as_ptr(&self) -> *const u8 {
        self.ptr
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl Drop for MmapStack {
    fn drop(&mut self) {
        #[cfg(unix)]
        unsafe {
            let _ = libc::munmap(self.ptr as *mut libc::c_void, self.len);
        }
    }
}

#[repr(C)]
pub struct IrisEngine {
    pub stack: Vec<Value>,
    frames: Vec<CallFrame>,
    globals: Vec<Value>,
    try_frames: Vec<TryFrame>,
    pub global_id: usize,
    pub thread_idx: usize,
    pub block_idx: usize,
    pub papers: std::collections::HashMap<String, crate::builder::paper::Paper>,
    pub data_stacks: [MmapStack; 4],
    pub data_stack_cursors: [usize; 4],
    pub freed_ptrs: std::collections::HashSet<usize>,
    pub shared_buffers: Vec<std::sync::Arc<Vec<u8>>>,
    pub struct_string_fields: std::collections::HashMap<(usize, usize), Value>,
    pub struct_sizes: std::collections::HashMap<String, usize>,
    pub region_stack: Vec<(u16, usize)>,
    pub rc_counts: std::collections::HashMap<usize, usize>,
}

struct CallFrame {
    function: Rc<Function>,
    ip: usize,
    stack_base: usize,
    locals: Vec<Value>,
}

impl CallFrame {
        #[allow(dead_code)]
    pub fn new(function: Rc<Function>, stack_base: usize) -> Self {
        CallFrame {
            function,
            ip: 0,
            stack_base,
            locals: Vec::new(),
        }
    }
}

struct TryFrame {
    ip: usize,
    stack_size: usize,
}

impl IrisEngine {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            frames: vec![],
            globals: Vec::new(),
            try_frames: Vec::new(),
            global_id: 0,
            thread_idx: 0,
            block_idx: 0,
            papers: std::collections::HashMap::new(),
            data_stacks: [
                MmapStack::new(DATA_STACK_RESERVE_BYTES),
                MmapStack::new(DATA_STACK_RESERVE_BYTES),
                MmapStack::new(DATA_STACK_RESERVE_BYTES),
                MmapStack::new(DATA_STACK_RESERVE_BYTES),
            ],
            data_stack_cursors: [0, 0, 0, 0],
            freed_ptrs: std::collections::HashSet::new(),
            shared_buffers: Vec::new(),
            struct_string_fields: std::collections::HashMap::new(),
            struct_sizes: std::collections::HashMap::new(),
            region_stack: Vec::new(),
            rc_counts: std::collections::HashMap::new(),
        }
    }

    pub fn data_stack_push(&mut self, stack_id: u8) -> usize {
        let idx = (stack_id as usize).min(3);
        self.data_stack_cursors[idx]
    }

    pub fn data_stack_pop(&mut self, stack_id: u8, saved_cursor: usize) {
        let idx = (stack_id as usize).min(3);
        self.data_stack_cursors[idx] = saved_cursor;
    }

    pub fn data_stack_alloc(&mut self, stack_id: u8, size: usize, align: usize) -> *mut u8 {
        let idx = (stack_id as usize).min(3);
        let cursor = self.data_stack_cursors[idx];
        let align_val = align.max(1);
        let aligned = (cursor + align_val - 1) & !(align_val - 1);
        let next = aligned + size;
        if self.data_stacks[idx].len() < next {
            panic!(
                "Iris data stack {idx} exhausted reserved {} bytes (requested {next})",
                self.data_stacks[idx].len()
            );
        }
        self.data_stack_cursors[idx] = next;
        unsafe { self.data_stacks[idx].as_mut_ptr().add(aligned) }
    }

    pub fn is_valid_data_stack_ptr(&self, addr: usize, size: usize) -> bool {
        if addr == 0 {
            return false;
        }
        for i in 0..4 {
            let base = self.data_stacks[i].as_ptr() as usize;
            let end = base + self.data_stack_cursors[i];
            if addr >= base && addr.saturating_add(size) <= end {
                return true;
            }
        }
        false
    }

    pub fn check_not_freed(&self, addr: usize) -> Result<(), EngineError> {
        #[cfg(debug_assertions)]
        if self.freed_ptrs.contains(&addr) {
            return Err(EngineError::InvalidOperand(format!(
                "Use-after-free detected on pointer 0x{:x}",
                addr
            )));
        }
        #[cfg(not(debug_assertions))]
        let _ = addr;
        Ok(())
    }

    pub fn register_paper(&mut self, paper: crate::builder::paper::Paper) -> &mut Self {
        self.papers.insert(paper.name.clone(), paper);
        self
    }

    pub fn get_paper(&self, name: &str) -> Option<&crate::builder::paper::Paper> {
        self.papers.get(name)
    }

    pub fn with_thread_context(mut self, global_id: usize, thread_idx: usize, block_idx: usize) -> Self {
        self.global_id = global_id;
        self.thread_idx = thread_idx;
        self.block_idx = block_idx;
        self
    }

    pub fn current_frame_stack_offset(&self) -> usize {
        self.frames.last().map_or(0, |frame| frame.stack_base)
    }

    pub fn push_frame(&mut self, function: Rc<Function>, arg_count: usize) -> Result<(), EngineError> {
        let stack_base = self.stack.len() - arg_count;
        let locals = self.stack[stack_base..].to_vec();
        let frame = CallFrame {
            function,
            ip: 0,
            stack_base,
            locals,
        };
        self.frames.push(frame);
        Ok(())
    }

    fn current_frame_mut(&mut self) -> Result<&mut CallFrame, EngineError> {
        self.frames.last_mut().ok_or(EngineError::NoActiveCallFrame)
    }

    fn current_frame(&self) -> Result<&CallFrame, EngineError> {
        self.frames.last().ok_or(EngineError::NoActiveCallFrame)
    }


    pub fn pop_stack(&mut self) -> Result<Value, EngineError> {
        self.stack.pop().ok_or(EngineError::StackUnderflow)
    }

    pub(super) fn peek_stack(&self, distance: usize) -> Result<&Value, EngineError> {
        if self.stack.len() > distance {
            Ok(&self.stack[self.stack.len() - 1 - distance])
        } else {
            Err(EngineError::StackUnderflow)
        }
    }


    pub fn get_global(&self, index: usize) -> Result<Value, EngineError> {
        self.globals.get(index).cloned().ok_or(EngineError::UndefinedVariable(format!("Global variable at index {} not found", index)))
    }

    pub fn set_global(&mut self, index: usize, value: Value) -> Result<(), EngineError> {
        if index >= self.globals.len() {
            return Err(EngineError::UndefinedVariable(format!("Global variable at index {} not found for setting", index)));
        }
        self.globals[index] = value;
        Ok(())
    }

    pub fn define_global(&mut self, index: usize, value: Value) {
        if index >= self.globals.len() {
            self.globals.resize(index + 1, Value::Null);
        }
        self.globals[index] = value;
    }

}
