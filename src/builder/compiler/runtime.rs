use super::*;

#[unsafe(no_mangle)]
#[allow(unused)]
pub extern "C" fn iris_print_logic(engine: *mut IrisEngine) {
    unsafe {
        let engine_ref = &mut *engine;

        if !engine_ref.stack.is_empty() {
            let value = engine_ref.stack.pop().unwrap();
            match value {
                Value::Str(ref s) => println!("{}", s),
                Value::I32(v) => println!("{}", v),
                Value::I64(v) => println!("{}", v),
                Value::F32(v) => {
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    crate::iris_std::__iris_std_io_println_dec(v as f64);
                }
                Value::F64(v) => {
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    crate::iris_std::__iris_std_io_println_dec(v);
                }
                Value::Bool(b) => println!("{}", b),
                Value::SmallStr { len, data } => {
                    let s = std::str::from_utf8(&data[..len as usize]).unwrap_or("");
                    println!("{}", s);
                }
                _ => println!("{:?}", value),
            }
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_push_f32_logic(engine: *mut IrisEngine, value: f32) {
    unsafe {
        (&mut *engine).stack.push(Value::F32(value));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_push_f64_logic(engine: *mut IrisEngine, value: f64) {
    unsafe {
        (&mut *engine).stack.push(Value::F64(value));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_push_str(engine: *mut IrisEngine, str_ptr: *const u8, len: usize) {
    unsafe {
        let slice = std::slice::from_raw_parts(str_ptr, len);
        if let Ok(s) = std::str::from_utf8(slice) {
            (*engine)
                .stack
                .push(Value::Str(std::rc::Rc::new(s.to_string())));
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_push_bool_logic(engine: *mut IrisEngine, value: bool) {
    unsafe {
        let engine_ref = &mut *engine;

        engine_ref.stack.push(Value::Bool(value));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_push_i32_logic(engine: *mut IrisEngine, value: i32) {
    unsafe {
        let engine_ref = &mut *engine;

        engine_ref.stack.push(Value::I32(value));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_push_i64_logic(engine: *mut IrisEngine, value: i64) {
    unsafe {
        let engine_ref = &mut *engine;

        engine_ref.stack.push(Value::I64(value));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_get_global_id(engine: *mut IrisEngine) -> i64 {
    unsafe { (*engine).global_id as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_get_thread_idx(engine: *mut IrisEngine) -> i64 {
    unsafe { (*engine).thread_idx as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_get_block_idx(engine: *mut IrisEngine) -> i64 {
    unsafe { (*engine).block_idx as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn iris_spawn_detached(name_ptr: *const u8, name_len: usize) {
    let slice = unsafe { std::slice::from_raw_parts(name_ptr, name_len) };
    if let Ok(name) = std::str::from_utf8(slice) {
        if let Some(paper) = crate::vm::pool::get_global_paper(name) {
            crate::vm::pool::IrisThreadPool::global().spawn(move || {
                let mut vm = IrisEngine::new();
                let _ = paper.run_vm(&mut vm);
            });
        }
    }
}
