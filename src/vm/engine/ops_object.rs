use super::*;

impl IrisEngine {
    pub(super) fn handle_call_dynamic_method(&mut self) -> Result<(), EngineError> {
        let arg_count = self.read_byte()? as usize;
        let method_name = self.pop_stack()?;
        let instance = self.peek_stack(arg_count)?.clone();

        if let Value::Str(name) = method_name {
            if let Value::Object(obj) = instance {
                if let Some(method_index) = obj.class.properties.get(name.as_ref()) {
                    self.handle_invoke_method(*method_index, arg_count)
                } else {
                    Err(EngineError::MethodNotFound(0))
                }
            } else {
                Err(EngineError::NonObjectValue)
            }
        } else {
            Err(EngineError::TypeMismatch("Method name must be a string".to_string()))
        }
    }

    pub(super) fn handle_initialize_class(&mut self) -> Result<(), EngineError> {

        Ok(())
    }

    pub(super) fn handle_check_cast_object(&mut self) -> Result<(), EngineError> {
        let class_val = self.pop_stack()?;
        let instance_val = self.peek_stack(0)?;
        if let (Value::Class(class), Value::Object(instance)) = (class_val, instance_val) {
            if instance.class.type_id == class.type_id {
                Ok(())
            } else {
                Err(EngineError::TypeMismatch("Invalid cast".to_string()))
            }
        } else {
            Err(EngineError::TypeMismatch("Invalid types for cast".to_string()))
        }
    }

    pub(super) fn handle_instance_of_check(&mut self) -> Result<(), EngineError> {
        let class_val = self.pop_stack()?;
        let instance_val = self.pop_stack()?;
        if let (Value::Class(class), Value::Object(instance)) = (class_val, instance_val) {
            let mut current_class = Some(instance.class.clone());
            let mut is_instance = false;
            while let Some(c) = current_class {
                if c.type_id == class.type_id {
                    is_instance = true;
                    break;
                }
                current_class = c.superclass.clone();
            }
            self.stack.push(Value::Bool(is_instance));
        } else {
            self.stack.push(Value::Bool(false));
        }
        Ok(())
    }

    pub(super) fn handle_load_method_handle(&mut self) -> Result<(), EngineError> {
        let method_index = self.read_u16()? as usize;
        let instance = self.pop_stack()?;
        if let Value::Object(obj) = instance {
            if let Some(method) = obj.class.find_method(method_index) {
                self.stack.push(Value::Function(method));
                Ok(())
            } else {
                Err(EngineError::MethodNotFound(method_index))
            }
        } else {
            Err(EngineError::NonObjectValue)
        }
    }

    pub(super) fn handle_bind_method_handle(&mut self) -> Result<(), EngineError> {

        Ok(())
    }

    pub(super) fn handle_get_virtual_table(&mut self) -> Result<(), EngineError> {

        Err(EngineError::InvalidOperand("GetVirtualTable is not supported".to_string()))
    }

    pub(super) fn handle_set_virtual_table(&mut self) -> Result<(), EngineError> {

        Err(EngineError::InvalidOperand("SetVirtualTable is not supported".to_string()))
    }

    pub(super) fn handle_allocate_object(&mut self) -> Result<(), EngineError> {

        Err(EngineError::InvalidOperand("AllocateObject is not supported, use CreateNewInstance".to_string()))
    }

    pub(super) fn handle_free_object(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        #[cfg(debug_assertions)]
        if let Value::Pointer(addr) = val {
            if addr != 0 && !self.freed_ptrs.insert(addr) {
                return Err(EngineError::InvalidOperand(format!(
                    "Double-free detected on object pointer 0x{:x}",
                    addr
                )));
            }
        }
        #[cfg(not(debug_assertions))]
        let _ = val;
        Ok(())
    }

    pub(super) fn handle_get_array_length(&mut self) -> Result<(), EngineError> {
        let array_val = self.pop_stack()?;
        if let Value::Array(arr) = array_val {
            self.stack.push(Value::I64(arr.borrow().len() as i64));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an array to get length".to_string()))
        }
    }

    pub(super) fn handle_resize_array(&mut self) -> Result<(), EngineError> {
        let size_val = self.pop_stack()?;
        let array_val = self.pop_stack()?;
        if let (Value::Array(arr), Value::I64(size)) = (array_val, size_val) {
            arr.borrow_mut().resize(size as usize, Value::Null);
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected an array and an integer size for resize".to_string()))
        }
    }

    pub(super) fn handle_get_array_index_float32(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("GetArrayIndexFloat32 is not supported".to_string()))
    }

    pub(super) fn handle_set_array_index_float32(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("SetArrayIndexFloat32 is not supported".to_string()))
    }

    pub(super) fn handle_get_array_index_fast_int32(&mut self) -> Result<(), EngineError> {
        self.handle_get_array_index()
    }

    pub(super) fn handle_set_array_index_fast_int32(&mut self) -> Result<(), EngineError> {
        self.handle_set_array_index()
    }

    pub(super) fn handle_map_contains_key(&mut self) -> Result<(), EngineError> {
        let key_val = self.pop_stack()?;
        let map_val = self.pop_stack()?;
        if let (Value::Map(map), Value::Str(key)) = (map_val, key_val) {
            self.stack.push(Value::Bool(map.borrow().contains_key(&key)));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a map and a string key for contains key".to_string()))
        }
    }

    pub(super) fn handle_map_remove_key(&mut self) -> Result<(), EngineError> {
        let key_val = self.pop_stack()?;
        let map_val = self.pop_stack()?;
        if let (Value::Map(map), Value::Str(key)) = (map_val, key_val) {
            let removed_val = map.borrow_mut().remove(&key).unwrap_or(Value::Null);
            self.stack.push(removed_val);
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a map and a string key for remove key".to_string()))
        }
    }

    pub(super) fn handle_map_get_or_default_value(&mut self) -> Result<(), EngineError> {
        let default_val = self.pop_stack()?;
        let key_val = self.pop_stack()?;
        let map_val = self.pop_stack()?;
        if let (Value::Map(map), Value::Str(key)) = (map_val, key_val) {
            let value = map.borrow().get(&key).cloned().unwrap_or(default_val);
            self.stack.push(value);
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("Expected a map, a string key and a default value for get or default".to_string()))
        }
    }

    pub(super) fn handle_spawn_detached(&mut self) -> Result<(), EngineError> {
        let const_idx = self.read_u16()? as usize;
        let name_val = self.current_frame()?.function.constants.get(const_idx).cloned();
        if let Some(Value::Str(name)) = name_val {
            let paper_opt = crate::vm::pool::get_global_paper(&name)
                .or_else(|| self.papers.get(name.as_str()).cloned());
            if let Some(paper) = paper_opt {
                crate::vm::pool::IrisThreadPool::global().spawn(move || {
                    let mut vm = IrisEngine::new();
                    let _ = paper.run_vm(&mut vm);
                });
            }
        }
        Ok(())
    }

    pub(super) fn handle_atomic_add_int32(&mut self) -> Result<(), EngineError> {
        use std::sync::atomic::{AtomicI32, Ordering};
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::Pointer(addr), Value::I32(delta)) if addr != 0 && addr % std::mem::align_of::<AtomicI32>() == 0 => {
                self.check_not_freed(addr)?;
                let cell = unsafe { &*(addr as *const AtomicI32) };
                let prev = cell.fetch_add(delta, Ordering::SeqCst);
                self.stack.push(Value::I32(prev));
                Ok(())
            }
            (Value::I32(a_val), Value::I32(b_val)) => {
                let cell = AtomicI32::new(a_val);
                let prev = cell.fetch_add(b_val, Ordering::SeqCst);
                self.stack.push(Value::I32(prev.wrapping_add(b_val)));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected (Pointer|I32, I32) for atomic add".to_string())),
        }
    }

    pub(super) fn handle_atomic_subtract_int32(&mut self) -> Result<(), EngineError> {
        use std::sync::atomic::{AtomicI32, Ordering};
        let b = self.pop_stack()?;
        let a = self.pop_stack()?;
        match (a, b) {
            (Value::Pointer(addr), Value::I32(delta)) if addr != 0 && addr % std::mem::align_of::<AtomicI32>() == 0 => {
                self.check_not_freed(addr)?;
                let cell = unsafe { &*(addr as *const AtomicI32) };
                let prev = cell.fetch_sub(delta, Ordering::SeqCst);
                self.stack.push(Value::I32(prev));
                Ok(())
            }
            (Value::I32(a_val), Value::I32(b_val)) => {
                let cell = AtomicI32::new(a_val);
                let prev = cell.fetch_sub(b_val, Ordering::SeqCst);
                self.stack.push(Value::I32(prev.wrapping_sub(b_val)));
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected (Pointer|I32, I32) for atomic subtract".to_string())),
        }
    }

    pub(super) fn handle_atomic_compare_and_swap_int32(&mut self) -> Result<(), EngineError> {
        use std::sync::atomic::{AtomicI32, Ordering};
        let expected = self.pop_stack()?;
        let new_val = self.pop_stack()?;
        let val = self.pop_stack()?;
        match (val, new_val, expected) {
            (Value::Pointer(addr), Value::I32(new_v), Value::I32(exp_v))
                if addr != 0 && addr % std::mem::align_of::<AtomicI32>() == 0 =>
            {
                self.check_not_freed(addr)?;
                let cell = unsafe { &*(addr as *const AtomicI32) };
                match cell.compare_exchange(exp_v, new_v, Ordering::SeqCst, Ordering::SeqCst) {
                    Ok(prev) => {
                        self.stack.push(Value::I32(prev));
                        self.stack.push(Value::Bool(true));
                    }
                    Err(actual) => {
                        self.stack.push(Value::I32(actual));
                        self.stack.push(Value::Bool(false));
                    }
                }
                Ok(())
            }
            (Value::I32(cur), Value::I32(new_v), Value::I32(exp_v)) => {
                let cell = AtomicI32::new(cur);
                match cell.compare_exchange(exp_v, new_v, Ordering::SeqCst, Ordering::SeqCst) {
                    Ok(_) => {
                        self.stack.push(Value::I32(new_v));
                        self.stack.push(Value::Bool(true));
                    }
                    Err(actual) => {
                        self.stack.push(Value::I32(actual));
                        self.stack.push(Value::Bool(false));
                    }
                }
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("Expected three values for atomic compare and swap".to_string())),
        }
    }

    pub(super) fn handle_enter_monitor(&mut self) -> Result<(), EngineError> {

        Ok(())
    }

    pub(super) fn handle_exit_monitor(&mut self) -> Result<(), EngineError> {

        Ok(())
    }

    pub(super) fn handle_yield_current_thread(&mut self) -> Result<(), EngineError> {

        std::thread::yield_now();
        Ok(())
    }

    pub(super) fn handle_call_with_inline_cache(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("CallWithInlineCache is not implemented".to_string()))
    }

    pub(super) fn handle_call_with_inline_cache_inline(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("CallWithInlineCacheInline is not implemented".to_string()))
    }

    pub(super) fn handle_get_property_with_inline_cache(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("GetPropertyWithInlineCache is not implemented".to_string()))
    }

    pub(super) fn handle_get_property_with_inline_cache_inline(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("GetPropertyWithInlineCacheInline is not implemented".to_string()))
    }

    pub(super) fn handle_set_property_with_inline_cache(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("SetPropertyWithInlineCache is not implemented".to_string()))
    }

    pub(super) fn handle_load_method_inline_cache(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("LoadMethodInlineCache is not implemented".to_string()))
    }

    pub(super) fn handle_megamorphic_method_call(&mut self) -> Result<(), EngineError> {
        Err(EngineError::InvalidOperand("MegamorphicMethodCall is not implemented".to_string()))
    }

        #[allow(dead_code)]

    pub(super) fn handle_invoke_method(&mut self, method_index: usize, arg_count: usize) -> Result<(), EngineError> {
        let _instance_index = self.stack.len() - 1 - arg_count;
        let instance_value = self.peek_stack(arg_count)?.clone();

        match instance_value {
            Value::Object(instance_rc) => {
                if let Some(method) = instance_rc.get_method(method_index) {
                    match method.kind {
                        crate::vm::function::FunctionKind::Paper => {

                        }
                        crate::vm::function::FunctionKind::Native => {
                            unsafe {
                                method.native.unwrap()(self as *mut IrisEngine);
                            }
                        }
                        crate::vm::function::FunctionKind::Bytecode => {
                            self.push_frame(method, arg_count)?;
                        }
                    }
                } else {
                    return Err(EngineError::MethodNotFound(method_index));
                }
            }
            _ => return Err(EngineError::NonObjectValue),
        }
        Ok(())
    }

    pub(super) fn handle_get_local_variable(&mut self, slot: usize) -> Result<(), EngineError> {
        let frame = self.current_frame_mut()?;
        if slot >= frame.locals.len() {
            frame.locals.resize(slot + 1, Value::Null);
        }
        let value = frame.locals[slot].clone();
        self.stack.push(value);
        Ok(())
    }

    pub(super) fn handle_set_local_variable(&mut self, slot: usize) -> Result<(), EngineError> {
        let value = self.pop_stack()?;
        let frame = self.current_frame_mut()?;
        if slot >= frame.locals.len() {
            frame.locals.resize(slot + 1, Value::Null);
        }
        frame.locals[slot] = value;
        Ok(())
    }

    pub(super) fn handle_get_global_variable(&mut self, slot: usize) -> Result<(), EngineError> {
        if slot >= self.globals.len() {
            return Err(EngineError::UndefinedVariable(format!("Global variable at slot {} not found", slot)));
        }
        let value = self.globals[slot].clone();
        self.stack.push(value);
        Ok(())
    }

    pub(super) fn handle_define_global_variable(&mut self, slot: usize) -> Result<(), EngineError> {
        let value = self.pop_stack()?;
        if slot >= self.globals.len() {
            self.globals.resize(slot + 1, Value::Null);
        }
        self.globals[slot] = value;
        Ok(())
    }

    pub(super) fn handle_set_global_variable(&mut self, slot: usize) -> Result<(), EngineError> {
        let value = self.peek_stack(0)?.clone();
        if slot >= self.globals.len() {
            return Err(EngineError::UndefinedVariable(format!("Global variable at slot {} not found for setting", slot)));
        }
        self.globals[slot] = value;
        Ok(())
    }

    pub(super) fn handle_get_object_property(&mut self, index: usize) -> Result<(), EngineError> {
        let instance = self.pop_stack()?;
        match instance {
            Value::Object(obj) => {
                if let Some(value) = obj.get_field(index) {
                    self.stack.push(value.clone());
                } else {
                    return Err(EngineError::UndefinedProperty(index));
                }
            }
            _ => return Err(EngineError::NonObjectValue),
        }
        Ok(())
    }

    pub(super) fn handle_set_object_property(&mut self, index: usize) -> Result<(), EngineError> {
        let value = self.pop_stack()?;
        let instance_val = self.pop_stack()?;
        match instance_val {
            Value::Object(mut obj) => {
                Rc::get_mut(&mut obj).ok_or(EngineError::InvalidOperand("Could not get mutable reference to object".to_string()))?.set_field(index, value);
            }
            _ => return Err(EngineError::NonObjectValue),
        }
        Ok(())
    }

    pub(super) fn handle_create_new_instance(&mut self) -> Result<(), EngineError> {
        let class_val = self.pop_stack()?;
        match class_val {
            Value::Class(class_rc) => {
                let instance = Instance::new(class_rc.clone());
                self.stack.push(Value::Object(Rc::new(instance)));
            }
            _ => return Err(EngineError::NonClassValue),
        }
        Ok(())
    }

    pub(super) fn handle_get_super_class_method(&mut self, index: usize) -> Result<(), EngineError> {
        let superclass_val = self.pop_stack()?;
        let instance_val = self.pop_stack()?;

        match (superclass_val, instance_val) {
            (Value::Class(superclass_rc), Value::Object(_instance_rc)) => {
                if let Some(method) = superclass_rc.find_method(index) {
                    self.stack.push(Value::Function(method));
                } else {
                    return Err(EngineError::MethodNotFound(index));
                }
            }
            _ => return Err(EngineError::TypeMismatch("GetSuper expects a Class and an Object on the stack.".to_string())),
        }
        Ok(())
    }

    pub(super) fn handle_define_class(&mut self, name_index: usize) -> Result<(), EngineError> {
        let name = match self.current_frame()?.function.constants().get(name_index).ok_or(EngineError::InvalidOperand("Class name constant not found".to_string()))? {
            Value::Str(s) => s.clone(),
            _ => return Err(EngineError::TypeMismatch("Class name is not a string".to_string())),
        };
        let class = Rc::new(Class::new(name.clone().to_string(), 0, None));
        self.stack.push(Value::Class(class));
        Ok(())
    }

    pub(super) fn handle_create_new_array(&mut self, num_elements: usize) -> Result<(), EngineError> {
        if self.stack.len() < num_elements {
            return Err(EngineError::StackUnderflow);
        }
        let elements: Vec<Value> = self.stack.drain(self.stack.len() - num_elements..).collect();
        self.stack.push(Value::Array(Rc::new(RefCell::new(elements))));
        Ok(())
    }

    pub(super) fn handle_get_array_index(&mut self) -> Result<(), EngineError> {
        let index_val = self.pop_stack()?;
        let array_val = self.pop_stack()?;

        match (array_val, index_val) {
            (Value::Array(arr), Value::I64(idx)) => {
                let array = arr.borrow();
                if idx < 0 {
                    return Err(EngineError::IndexOutOfBounds);
                }
                let u_idx = idx as usize;
                if u_idx >= array.len() {
                    return Err(EngineError::IndexOutOfBounds);
                }
                self.stack.push(array[u_idx].clone());
            }
            (Value::Str(s), Value::I64(idx)) => {
                let bytes = s.as_bytes();
                if idx < 0 || (idx as usize) >= bytes.len() {
                    return Err(EngineError::IndexOutOfBounds);
                }
                self.stack.push(Value::I64(bytes[idx as usize] as i64));
            }
            (Value::SmallStr { len, data }, Value::I64(idx)) => {
                if idx < 0 || (idx as usize) >= len as usize {
                    return Err(EngineError::IndexOutOfBounds);
                }
                self.stack.push(Value::I64(data[idx as usize] as i64));
            }
            _ => return Err(EngineError::TypeMismatch("GetIndex requires an array or string and an integer index.".to_string())),
        }
        Ok(())
    }

    pub(super) fn handle_set_array_index(&mut self) -> Result<(), EngineError> {
        let value = self.pop_stack()?;
        let index_val = self.pop_stack()?;
        let array_val = self.pop_stack()?;

        match (array_val, index_val) {
            (Value::Array(arr), Value::I64(idx)) => {
                let mut array = arr.borrow_mut();
                let u_idx = idx as usize;
                if u_idx >= array.len() {
                    array.resize(u_idx + 1, Value::Null);
                }
                array[u_idx] = value;
            }
            _ => return Err(EngineError::TypeMismatch("SetIndex requires an array and an integer index.".to_string())),
        }
        Ok(())
    }

    pub(super) fn handle_create_new_map(&mut self, num_entries: usize) -> Result<(), EngineError> {
        if self.stack.len() < num_entries * 2 {
            return Err(EngineError::StackUnderflow);
        }
        let mut map = HashMap::with_capacity(num_entries);
        for _ in 0..num_entries {
            let value = self.pop_stack()?;
            let key_val = self.pop_stack()?;
            if let Value::Str(key) = key_val {
                map.insert(key, value);
            } else {
                return Err(EngineError::NonStringKey);
            }
        }
        self.stack.push(Value::Map(Rc::new(RefCell::new(map))));
        Ok(())
    }

    pub(super) fn handle_get_object_field(&mut self, name_index: usize) -> Result<(), EngineError> {
        let name = match self.current_frame()?.function.constants().get(name_index).ok_or(EngineError::InvalidOperand("Field name constant not found".to_string()))? {
            Value::Str(s) => s.clone(),
            _ => return Err(EngineError::TypeMismatch("Field name is not a string".to_string())),
        };
        let map_val = self.pop_stack()?;
        match map_val {
            Value::Map(map_rc) => {
                let map = map_rc.borrow();
                let value = map.get(&name.to_string()).cloned().unwrap_or(Value::Null);
                self.stack.push(value);
            }
            _ => return Err(EngineError::TypeMismatch("GetField can only operate on maps.".to_string())),
        }
        Ok(())
    }

    pub(super) fn handle_set_object_field(&mut self, name_index: usize) -> Result<(), EngineError> {
        let name = match self.current_frame()?.function.constants().get(name_index).ok_or(EngineError::InvalidOperand("Field name constant not found".to_string()))? {
            Value::Str(s) => s.clone(),
            _ => return Err(EngineError::TypeMismatch("Field name is not a string".to_string())),
        };
        let value = self.pop_stack()?;
        let map_val = self.pop_stack()?;

        match map_val {
            Value::Map(map_rc) => {
                map_rc.borrow_mut().insert(name, value);
            }
            _ => return Err(EngineError::TypeMismatch("SetField can only operate on maps.".to_string())),
        }
        Ok(())
    }

    pub(super) fn handle_alloc_stack_struct(&mut self) -> Result<(), EngineError> {
        let size = self.read_u16()? as usize;
        let alloc_size = size.max(16);
        let ptr = self.data_stack_alloc(0, alloc_size, 8);
        let addr = ptr as usize;
        #[cfg(debug_assertions)]
        self.freed_ptrs.remove(&addr);
        unsafe {
            std::ptr::write_bytes(ptr, 0, alloc_size);
        }
        self.stack.push(Value::Pointer(addr));
        Ok(())
    }

    pub(super) fn handle_alloc_struct(&mut self) -> Result<(), EngineError> {
        let size = self.read_u16()? as usize;
        if size == 0 {
            match self.stack.last().cloned() {
                Some(Value::Pointer(addr)) => {
                    self.rc_counts.entry(addr).or_insert(1);
                    return Ok(());
                }
                Some(Value::RawMemory(mem)) => {
                    let key = Rc::as_ptr(&mem) as usize;
                    self.rc_counts.entry(key).or_insert(1);
                    return Ok(());
                }
                _ => {
                    let bytes = match self.stack.last().and_then(crate::vm::gpu::encode_own_scalar) {
                        Some(encoded) => {
                            let _ = self.stack.pop();
                            encoded
                        }
                        None => vec![0u8; 64],
                    };
                    let mem = Rc::new(RefCell::new(bytes));
                    let key = Rc::as_ptr(&mem) as usize;
                    self.rc_counts.insert(key, 1);
                    self.stack.push(Value::RawMemory(mem));
                    return Ok(());
                }
            }
        }
        self.stack.push(Value::RawMemory(Rc::new(RefCell::new(vec![0u8; size.max(16)]))));
        Ok(())
    }

    pub(super) fn handle_get_struct_field(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let size_code = self.read_byte()?;
        let target = self.pop_stack()?;
        match target {
            Value::Pointer(addr) => {
                self.check_not_freed(addr)?;
                if let Some(s) = self.struct_string_fields.get(&(addr, offset)).cloned() {
                    self.stack.push(s);
                    return Ok(());
                }
                let sz = (size_code as usize / 8).max(1);
                if cfg!(debug_assertions) && !self.is_valid_data_stack_ptr(addr + offset, sz) {
                    return Err(EngineError::IndexOutOfBounds);
                }
                let ptr = (addr + offset) as *const u8;
                unsafe {
                    match size_code {
                        8 => self.stack.push(Value::I8(std::ptr::read_unaligned(ptr as *const i8))),
                        16 => self.stack.push(Value::I16(std::ptr::read_unaligned(ptr as *const i16))),
                        32 => self.stack.push(Value::I32(std::ptr::read_unaligned(ptr as *const i32))),
                        64 => self.stack.push(Value::I64(std::ptr::read_unaligned(ptr as *const i64))),
                        _ => self.stack.push(Value::I32(0)),
                    }
                }
                Ok(())
            }
            Value::RawMemory(mem) => {
                let mem_key = Rc::as_ptr(&mem) as usize;
                if let Some(s) = self.struct_string_fields.get(&(mem_key, offset)).cloned() {
                    self.stack.push(s);
                    return Ok(());
                }
                let bytes = mem.borrow();
                match size_code {
                    8 => {
                        let v = bytes.get(offset).copied().unwrap_or(0);
                        self.stack.push(Value::I8(v as i8));
                    }
                    16 => {
                        let slice = bytes.get(offset..offset + 2).unwrap_or(&[0, 0]);
                        let v = i16::from_le_bytes(slice.try_into().unwrap());
                        self.stack.push(Value::I16(v));
                    }
                    32 => {
                        let slice = bytes.get(offset..offset + 4).unwrap_or(&[0, 0, 0, 0]);
                        let v = i32::from_le_bytes(slice.try_into().unwrap());
                        self.stack.push(Value::I32(v));
                    }
                    64 => {
                        let slice = bytes.get(offset..offset + 8).unwrap_or(&[0, 0, 0, 0, 0, 0, 0, 0]);
                        let v = i64::from_le_bytes(slice.try_into().unwrap());
                        self.stack.push(Value::I64(v));
                    }
                    _ => self.stack.push(Value::I32(0)),
                }
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("GetStructField expected RawMemory or Pointer".into())),
        }
    }

    pub(super) fn handle_set_struct_field(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        let size_code = self.read_byte()?;
        let val = self.pop_stack()?;
        let target = self.peek_stack(0)?.clone();
        match target {
            Value::Pointer(addr) => {
                self.check_not_freed(addr)?;
                if matches!(val, Value::Str(_) | Value::SmallStr { .. }) {
                    self.struct_string_fields.insert((addr, offset), val);
                    return Ok(());
                }
                self.struct_string_fields.remove(&(addr, offset));
                let sz = (size_code as usize / 8).max(1);
                if cfg!(debug_assertions) && !self.is_valid_data_stack_ptr(addr + offset, sz) {
                    return Err(EngineError::IndexOutOfBounds);
                }
                let ptr = (addr + offset) as *mut u8;
                unsafe {
                    match val {
                        Value::I8(v) => std::ptr::write_unaligned(ptr as *mut i8, v),
                        Value::I16(v) => std::ptr::write_unaligned(ptr as *mut i16, v),
                        Value::I32(v) => std::ptr::write_unaligned(ptr as *mut i32, v),
                        Value::I64(v) => std::ptr::write_unaligned(ptr as *mut i64, v),
                        Value::F32(v) => std::ptr::write_unaligned(ptr as *mut f32, v),
                        Value::F64(v) => std::ptr::write_unaligned(ptr as *mut f64, v),
                        _ => {}
                    }
                }
                Ok(())
            }
            Value::RawMemory(mem) => {
                let mem_key = Rc::as_ptr(&mem) as usize;
                if matches!(val, Value::Str(_) | Value::SmallStr { .. }) {
                    self.struct_string_fields.insert((mem_key, offset), val);
                    return Ok(());
                }
                self.struct_string_fields.remove(&(mem_key, offset));
                let mut bytes = mem.borrow_mut();
                let sz = (size_code as usize / 8).max(1);
                if bytes.len() < offset + sz {
                    bytes.resize(offset + sz, 0);
                }
                match val {
                    Value::I8(v) => bytes[offset] = v as u8,
                    Value::I16(v) => bytes[offset..offset + 2].copy_from_slice(&v.to_le_bytes()),
                    Value::I32(v) => bytes[offset..offset + 4].copy_from_slice(&v.to_le_bytes()),
                    Value::I64(v) => bytes[offset..offset + 8].copy_from_slice(&v.to_le_bytes()),
                    Value::F32(v) => bytes[offset..offset + 4].copy_from_slice(&v.to_le_bytes()),
                    Value::F64(v) => bytes[offset..offset + 8].copy_from_slice(&v.to_le_bytes()),
                    _ => {}
                }
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("SetStructField expected RawMemory or Pointer".into())),
        }
    }

    pub(super) fn handle_get_struct_field_ptr(&mut self) -> Result<(), EngineError> {
        let offset = self.read_u16()? as usize;
        self.stack.push(Value::Pointer(offset));
        Ok(())
    }

    pub(super) fn handle_call_method(&mut self) -> Result<(), EngineError> {
        let const_idx = self.read_u16()? as usize;
        let arg_count = self.read_byte()? as usize;
        let name_val = self.current_frame()?.function.constants.get(const_idx).cloned();
        let Some(Value::Str(name)) = name_val else {
            return Ok(());
        };
        if let Some(paper) = self.papers.get(name.as_str()).cloned() {
            let context = inkwell::context::Context::create();
            let module = context.create_module(&paper.name);
            let rfc = crate::builder::compiler::RuntimeFunctionCompiler::new(&context, module);
            let chunk = rfc
                .ivm_compile_with_structs(paper.clone(), &self.struct_sizes)
                .ok_or_else(|| EngineError::InvalidOperand("Failed to compile called Paper".into()))?;
            let func = Rc::new(Function::new_bytecode(paper.name.clone(), arg_count, chunk.code, chunk.constants));
            self.push_frame(func, arg_count)?;
            return Ok(());
        }
        let val_to_str = |v: &Value| -> Option<String> {
            match v {
                Value::Str(s) => Some(s.to_string()),
                Value::SmallStr { len, data } => {
                    std::str::from_utf8(&data[..*len as usize]).ok().map(|s| s.to_string())
                }
                Value::RawMemory(mem) => {
                    let bytes = mem.borrow();
                    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                    std::str::from_utf8(&bytes[..end]).ok().map(|s| s.to_string())
                }
                _ => None,
            }
        };
        match name.as_str() {
            "__iris_print" if arg_count >= 1 => {
                let v = self.pop_stack()?;
                for _ in 1..arg_count { let _ = self.pop_stack(); }
                match &v {
                    Value::Str(s) => print!("{}", s),
                    Value::SmallStr { len, data } => {
                        if let Ok(s) = std::str::from_utf8(&data[..*len as usize]) {
                            print!("{}", s);
                        } else {
                            print!("{:?}", v);
                        }
                    }
                    Value::RawMemory(mem) => {
                        let bytes = mem.borrow();
                        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                        print!("{}", String::from_utf8_lossy(&bytes[..end]));
                    }
                    Value::I64(n) => print!("{}", n),
                    Value::F64(f) => print!("{}", f),
                    Value::Bool(b) => print!("{}", b),
                    other => print!("{:?}", other),
                }
            }
            "__iris_str_new" => {
                let v = self.pop_stack()?;
                for _ in 1..arg_count { let _ = self.pop_stack(); }
                let s = val_to_str(&v).unwrap_or_default();
                self.stack.push(Value::RawMemory(Rc::new(RefCell::new(s.into_bytes()))));
            }
            "__iris_str_push_str" => {
                let rhs = self.pop_stack()?;
                let base = self.pop_stack()?;
                for _ in 2..arg_count { let _ = self.pop_stack(); }
                let append = val_to_str(&rhs).unwrap_or_default();
                if let Value::RawMemory(mem) = base {
                    mem.borrow_mut().extend_from_slice(append.as_bytes());
                }
            }
            "__iris_str_push_char" => {
                let ch = self.pop_stack()?;
                let base = self.pop_stack()?;
                for _ in 2..arg_count { let _ = self.pop_stack(); }
                let byte = match ch {
                    Value::U8(b) => b,
                    Value::I8(b) => b as u8,
                    Value::I32(n) => n as u8,
                    Value::I64(n) => n as u8,
                    _ => 0,
                };
                if let Value::RawMemory(mem) = base {
                    mem.borrow_mut().push(byte);
                }
            }
            "__iris_str_pop" => {
                let base = self.pop_stack()?;
                for _ in 1..arg_count { let _ = self.pop_stack(); }
                let popped = if let Value::RawMemory(mem) = base {
                    mem.borrow_mut().pop().unwrap_or(0)
                } else {
                    0
                };
                self.stack.push(Value::I64(popped as i64));
            }
            "__iris_str_clear" => {
                let base = self.pop_stack()?;
                for _ in 1..arg_count { let _ = self.pop_stack(); }
                if let Value::RawMemory(mem) = base {
                    mem.borrow_mut().clear();
                }
            }
            "__iris_str_as_ptr" => {
                let base = self.pop_stack()?;
                for _ in 1..arg_count { let _ = self.pop_stack(); }
                let s = val_to_str(&base).unwrap_or_default();
                self.stack.push(Value::Str(Rc::new(s)));
            }
            "__iris_str_len" => {
                let v = self.pop_stack()?;
                for _ in 1..arg_count { let _ = self.pop_stack(); }
                let len = val_to_str(&v).map(|s| s.len() as i64).unwrap_or(0);
                self.stack.push(Value::I64(len));
            }
            "__iris_str_concat" if arg_count >= 2 => {
                let b = self.pop_stack()?;
                let a = self.pop_stack()?;
                for _ in 2..arg_count { let _ = self.pop_stack(); }
                let out = format!(
                    "{}{}",
                    val_to_str(&a).unwrap_or_default(),
                    val_to_str(&b).unwrap_or_default()
                );
                self.stack.push(Value::Str(Rc::new(out)));
            }
            "__iris_str_eq" if arg_count >= 2 => {
                let b = self.pop_stack()?;
                let a = self.pop_stack()?;
                for _ in 2..arg_count { let _ = self.pop_stack(); }
                self.stack.push(Value::Bool(val_to_str(&a) == val_to_str(&b)));
            }
            "__iris_str_slice" if arg_count >= 3 => {
                let end_v = self.pop_stack()?;
                let start_v = self.pop_stack()?;
                let s_v = self.pop_stack()?;
                for _ in 3..arg_count { let _ = self.pop_stack(); }
                let s = val_to_str(&s_v).unwrap_or_default();
                let start = match start_v { Value::I64(n) => n.max(0) as usize, _ => 0 }.min(s.len());
                let end = match end_v { Value::I64(n) => n.max(0) as usize, _ => s.len() }.min(s.len());
                let sliced = if start <= end { s[start..end].to_string() } else { String::new() };
                self.stack.push(Value::Str(Rc::new(sliced)));
            }
            "__iris_own_dup" if arg_count >= 1 => {
                let v = self.pop_stack()?;
                match &v {
                    Value::Pointer(addr) if *addr != 0 => {
                        *self.rc_counts.entry(*addr).or_insert(1) += 1;
                    }
                    Value::RawMemory(mem) => {
                        let key = Rc::as_ptr(mem) as usize;
                        *self.rc_counts.entry(key).or_insert(1) += 1;
                    }
                    _ => {}
                }
            }
            "__iris_weak_ref" if arg_count >= 1 => {
                let v = self.pop_stack()?;
                let key = match &v {
                    Value::Pointer(addr) if *addr != 0 => Some(*addr),
                    Value::RawMemory(mem) => Some(Rc::as_ptr(mem) as usize),
                    _ => None,
                };
                if let Some(k) = key {
                    self.rc_counts.entry(k).or_insert(1);
                }
            }
            "__iris_weak_load" if arg_count >= 1 => {
                let v = self.pop_stack()?;
                let alive = match &v {
                    Value::Pointer(addr) if *addr != 0 => self.rc_counts.contains_key(addr),
                    Value::RawMemory(mem) => {
                        let key = Rc::as_ptr(mem) as usize;
                        self.rc_counts.contains_key(&key)
                    }
                    _ => false,
                };
                if alive {
                    self.stack.push(v);
                } else {
                    self.stack.push(Value::Null);
                }
            }
            "__iris_fence_acq" => {
                std::sync::atomic::fence(std::sync::atomic::Ordering::Acquire);
            }
            "__iris_fence_rel" => {
                std::sync::atomic::fence(std::sync::atomic::Ordering::Release);
            }
            "__iris_fence_acqrel" => {
                std::sync::atomic::fence(std::sync::atomic::Ordering::AcqRel);
            }
            "__iris_fence_seqcst" => {
                std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
            }
            "__iris_fence_relaxed" => {}
            _ => {}
        }
        Ok(())
    }

    pub(super) fn handle_alloc_raw(&mut self) -> Result<(), EngineError> {
        let size = self.read_u16()? as usize;
        self.stack.push(Value::RawMemory(Rc::new(RefCell::new(vec![0u8; size]))));
        Ok(())
    }

    pub(super) fn handle_free_raw(&mut self) -> Result<(), EngineError> {
        let val = self.pop_stack()?;
        match val {
            Value::Pointer(addr) if addr != 0 => {
                if let Some(cnt) = self.rc_counts.get_mut(&addr) {
                    if *cnt > 1 {
                        *cnt -= 1;
                        return Ok(());
                    }
                    self.rc_counts.remove(&addr);
                }
                self.struct_string_fields.retain(|(a, _), _| *a != addr);
                #[cfg(debug_assertions)]
                if !self.freed_ptrs.insert(addr) {
                    return Err(EngineError::InvalidOperand(format!(
                        "Double-free detected on raw pointer 0x{:x}",
                        addr
                    )));
                }
            }
            Value::RawMemory(mem) => {
                let key = Rc::as_ptr(&mem) as usize;
                if let Some(cnt) = self.rc_counts.get_mut(&key) {
                    if *cnt > 1 {
                        *cnt -= 1;
                        return Ok(());
                    }
                    self.rc_counts.remove(&key);
                }
                self.struct_string_fields.retain(|(a, _), _| *a != key);
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn handle_load_ptr(&mut self) -> Result<(), EngineError> {
        let size_code = self.read_byte()?;
        let val1 = self.pop_stack()?;
        if !self.stack.is_empty() && matches!(self.stack.last(), Some(Value::RawMemory(_))) {
            let buf = self.pop_stack()?;
            if let Value::RawMemory(mem) = buf {
                let idx = match val1 {
                    Value::I32(i) => i as usize,
                    Value::I64(i) => i as usize,
                    Value::U32(u) => u as usize,
                    Value::U64(u) => u as usize,
                    _ => 0,
                };
                let bytes = mem.borrow();
                let sz = match size_code {
                    8 => 1,
                    16 => 2,
                    32 => 4,
                    _ => 8,
                };
                let offset = idx * sz;
                if offset + sz <= bytes.len() {
                    let slice = &bytes[offset..offset + sz];
                    match size_code {
                        8 => self.stack.push(Value::I8(slice[0] as i8)),
                        16 => self.stack.push(Value::I16(i16::from_le_bytes(slice.try_into().unwrap()))),
                        32 => self.stack.push(Value::I32(i32::from_le_bytes(slice.try_into().unwrap()))),
                        _ => self.stack.push(Value::I64(i64::from_le_bytes(slice.try_into().unwrap()))),
                    }
                } else {
                    self.stack.push(Value::I32(0));
                }
                return Ok(());
            }
        }
        match val1 {
            Value::Pointer(addr) => {
                match size_code {
                    32 => self.stack.push(Value::I32(addr as i32)),
                    64 => self.stack.push(Value::I64(addr as i64)),
                    _ => self.stack.push(Value::I32(0)),
                }
                Ok(())
            }
            Value::RawMemory(mem) => {
                let bytes = mem.borrow();
                match size_code {
                    8 => self.stack.push(Value::I8(bytes.get(0).copied().unwrap_or(0) as i8)),
                    16 => {
                        let slice = bytes.get(0..2).unwrap_or(&[0, 0]);
                        self.stack.push(Value::I16(i16::from_le_bytes(slice.try_into().unwrap())));
                    }
                    32 => {
                        let slice = bytes.get(0..4).unwrap_or(&[0, 0, 0, 0]);
                        self.stack.push(Value::I32(i32::from_le_bytes(slice.try_into().unwrap())));
                    }
                    _ => {
                        let slice = bytes.get(0..8).unwrap_or(&[0, 0, 0, 0, 0, 0, 0, 0]);
                        self.stack.push(Value::I64(i64::from_le_bytes(slice.try_into().unwrap())));
                    }
                }
                Ok(())
            }
            _ => Err(EngineError::TypeMismatch("LoadPtr expected Pointer or RawMemory".into())),
        }
    }

    pub(super) fn handle_store_ptr(&mut self) -> Result<(), EngineError> {
        let size_code = self.read_byte()?;
        let val = self.pop_stack()?;
        let idx_or_ptr = self.pop_stack()?;
        if !self.stack.is_empty() && matches!(self.stack.last(), Some(Value::RawMemory(_))) {
            let buf = self.pop_stack()?;
            if let Value::RawMemory(mem) = buf {
                let idx = match idx_or_ptr {
                    Value::I32(i) => i as usize,
                    Value::I64(i) => i as usize,
                    _ => 0,
                };
                let mut bytes = mem.borrow_mut();
                let sz = match size_code {
                    8 => 1,
                    16 => 2,
                    32 => 4,
                    _ => 8,
                };
                let offset = idx * sz;
                if bytes.len() < offset + sz {
                    bytes.resize(offset + sz, 0);
                }
                match val {
                    Value::I8(v) => bytes[offset] = v as u8,
                    Value::I16(v) => bytes[offset..offset + 2].copy_from_slice(&v.to_le_bytes()),
                    Value::I32(v) => bytes[offset..offset + 4].copy_from_slice(&v.to_le_bytes()),
                    Value::I64(v) => bytes[offset..offset + 8].copy_from_slice(&v.to_le_bytes()),
                    Value::F32(v) => bytes[offset..offset + 4].copy_from_slice(&v.to_le_bytes()),
                    Value::F64(v) => bytes[offset..offset + 8].copy_from_slice(&v.to_le_bytes()),
                    _ => {}
                }
                return Ok(());
            }
        }
        if let Value::RawMemory(mem) = idx_or_ptr {
            let mut bytes = mem.borrow_mut();
            match val {
                Value::I8(v) => {
                    if bytes.is_empty() { bytes.push(v as u8); } else { bytes[0] = v as u8; }
                }
                Value::I16(v) => {
                    if bytes.len() < 2 { bytes.resize(2, 0); }
                    bytes[..2].copy_from_slice(&v.to_le_bytes());
                }
                Value::I32(v) => {
                    if bytes.len() < 4 { bytes.resize(4, 0); }
                    bytes[..4].copy_from_slice(&v.to_le_bytes());
                }
                Value::I64(v) => {
                    if bytes.len() < 8 { bytes.resize(8, 0); }
                    bytes[..8].copy_from_slice(&v.to_le_bytes());
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub(super) fn handle_offset_ptr(&mut self) -> Result<(), EngineError> {
        let offset = self.read_i16()? as i64;
        let ptr = self.pop_stack()?;
        if let Value::Pointer(addr) = ptr {
            self.stack.push(Value::Pointer((addr as i64 + offset) as usize));
            Ok(())
        } else {
            Err(EngineError::TypeMismatch("OffsetPtr expected Pointer".into()))
        }
    }

    pub(super) fn handle_kernel_launch(&mut self) -> Result<(), EngineError> {
        let _kernel_idx = self.read_u16()?;
        Ok(())
    }

    pub(super) fn handle_device_memory_alloc(&mut self) -> Result<(), EngineError> {
        let size = self.read_u16()? as usize;
        self.stack.push(Value::RawMemory(Rc::new(RefCell::new(vec![0u8; size]))));
        Ok(())
    }

    pub(super) fn handle_copy_to_device(&mut self) -> Result<(), EngineError> {
        let _buf_idx = self.read_u16()?;
        Ok(())
    }

    pub(super) fn handle_copy_from_device(&mut self) -> Result<(), EngineError> {
        let _buf_idx = self.read_u16()?;
        Ok(())
    }

}
