unsafe extern "C" {

    pub fn __iris_std_math_abs(val: f64) -> f64;
    pub fn __iris_std_math_abs_i64(val: i64) -> i64;
    pub fn __iris_std_math_sqrt(val: f64) -> f64;
    pub fn __iris_std_math_sin(val: f64) -> f64;
    pub fn __iris_std_math_cos(val: f64) -> f64;
    pub fn __iris_std_math_pow(base: f64, exp: f64) -> f64;
    pub fn __iris_std_math_floor(val: f64) -> f64;
    pub fn __iris_std_math_ceil(val: f64) -> f64;
    pub fn __iris_std_math_min(a: f64, b: f64) -> f64;
    pub fn __iris_std_math_max(a: f64, b: f64) -> f64;
    pub fn __iris_std_math_min_i64(a: i64, b: i64) -> i64;
    pub fn __iris_std_math_max_i64(a: i64, b: i64) -> i64;
    pub fn __iris_std_math_fma(a: f64, b: f64, c: f64) -> f64;

    pub fn __iris_std_arith_add(a: u64, b: u64) -> u64;
    pub fn __iris_std_arith_sub(a: u64, b: u64) -> u64;
    pub fn __iris_std_arith_mul(a: u64, b: u64) -> u64;
    pub fn __iris_std_arith_div(a: u64, b: u64) -> u64;
    pub fn __iris_std_arith_idiv(a: u64, b: u64) -> u64;
    pub fn __iris_std_arith_mod(a: u64, b: u64) -> u64;

    pub fn __iris_std_val_eq(a: u64, b: u64) -> u64;
    pub fn __iris_std_val_lt(a: u64, b: u64) -> u64;
    pub fn __iris_std_val_le(a: u64, b: u64) -> u64;
    pub fn __iris_std_val_len(v: u64) -> u64;
    pub fn __iris_std_debug_call_check(closure: u64, proto_id: u64, line: u64);

    pub fn __iris_std_mem_copy(dst: u64, src: u64, bytes: usize);
    pub fn __iris_std_mem_set(dst: u64, val: u8, bytes: usize);
    pub fn __iris_std_mem_compare(a: u64, b: u64, bytes: usize) -> i32;

    pub fn __iris_std_stack_alloc(stack_id: u8, bytes: usize, align: usize) -> u64;
    pub fn __iris_std_stack_top(stack_id: u8) -> u64;
    pub fn __iris_std_stack_set_top(stack_id: u8, target_top: u64);
    pub fn __iris_std_stack_reset(stack_id: u8);
    pub fn __iris_std_free(ptr: u64);
    pub fn __iris_std_region_enter(region_id: u16) -> u64;
    pub fn __iris_std_region_alloc(region_id: u16, size: u64, align: u16) -> u64;
    pub fn __iris_std_region_exit(region_id: u16);
    pub fn __iris_std_own_alloc(class_id: u16, flags: u8, payload_bytes: usize) -> u64;
    pub fn __iris_std_own_dup(ptr: u64);
    pub fn __iris_std_own_drop(ptr: u64);
    pub fn __iris_std_own_reuse(ptr: u64, class_id: u16, flags: u8, payload_bytes: usize) -> u64;
    pub fn __iris_std_weak_ref(target_ptr: u64) -> u64;
    pub fn __iris_std_weak_load(weak_ptr: u64) -> u64;
    pub fn __iris_std_collect_cycles() -> usize;
    pub fn __iris_std_slab_grow(slab_ptr: *mut std::ffi::c_void, size: usize, align: usize) -> u64;
    pub fn __iris_std_tls_slab_grow(
        inline_slab_ptr: *mut std::ffi::c_void,
        size: usize,
        align: usize,
    ) -> u64;

    pub fn __iris_std_vec_alloc(elem_size: usize, initial_cap: usize) -> u64;
    pub fn __iris_std_vec_push(vec_ptr: u64, val: u64);
    pub fn __iris_std_vec_pop(vec_ptr: u64) -> u64;
    pub fn __iris_std_vec_get(vec_ptr: u64, index: usize) -> u64;
    pub fn __iris_std_vec_set(vec_ptr: u64, index: usize, val: u64);
    pub fn __iris_std_vec_len(vec_ptr: u64) -> usize;

    pub fn __iris_std_str_alloc(bytes: *const u8, len: usize) -> u64;
    pub fn __iris_std_str_concat(s1: u64, s2: u64) -> u64;
    pub fn __iris_std_str_concat_n(count: u64, vals_addr: u64, kinds_mask: u64) -> u64;
    pub fn __iris_std_str_sub(s: u64, start: i64, len: i64) -> u64;
    pub fn __iris_std_str_byte_at(s: u64, idx: usize) -> u8;
    pub fn __iris_std_str_cmp(s1: u64, s2: u64) -> i32;
    pub fn __iris_std_str_len(s: u64) -> usize;
    pub fn __iris_std_str_bytes(s: u64) -> *const u8;

    pub fn __iris_std_map_alloc(initial_cap: usize) -> u64;
    pub fn __iris_std_map_set(map_ptr: u64, key: u64, val: u64);
    pub fn __iris_std_map_get(map_ptr: u64, key: u64) -> u64;
    pub fn __iris_std_map_has(map_ptr: u64, key: u64) -> i32;

    pub fn __iris_std_table_alloc(initial_array_cap: usize, initial_hash_cap: usize) -> u64;
    pub fn __iris_std_table_set_metatable(table_ptr: u64, mt_ptr: u64);
    pub fn __iris_std_table_get_metatable(table_ptr: u64) -> u64;
    pub fn __iris_std_table_set(table_ptr: u64, key: u64, val: u64);
    pub fn __iris_std_table_get(table_ptr: u64, key: u64) -> u64;
    pub fn __iris_std_table_get_any(table_ptr: u64, key: u64) -> u64;
    pub fn __iris_std_table_set_any(table_ptr: u64, key: u64, val: u64);
    pub fn __iris_std_table_ensure_arr(table_ptr: u64, min_cap: u64) -> u64;
    pub fn __iris_std_table_ensure_arr_w(table_ptr: u64, min_cap: u64) -> u64;
    pub fn __iris_std_table_set_arr_len(table_ptr: u64, new_len: u64);
    pub fn __iris_std_table_concat(tbl_ptr: u64, sep_ptr: u64) -> u64;
    pub fn __iris_std_table_unpack(tbl_ptr: u64, out_args: *mut u64, max_count: usize) -> u64;
    pub fn __iris_std_table_sort(tbl_ptr: u64);
    pub fn __iris_std_table_has(table_ptr: u64, key: u64) -> i32;
    pub fn __iris_std_table_raw_get(table_ptr: u64, key: u64) -> u64;
    pub fn __iris_std_table_raw_set(table_ptr: u64, key: u64, val: u64);
    pub fn __iris_std_table_dispatch_mmbin(op_tag: u32, op1: u64, op2: u64) -> u64;

    pub fn __iris_std_table_inext(table_ptr: u64, inout_index: *mut u64, out_val: *mut u64) -> i32;
    pub fn __iris_std_table_next(table_ptr: u64, inout_key: *mut u64, out_val: *mut u64) -> i32;
    pub fn __iris_std_vararg_pack(args: *const u64, count: usize) -> u64;
    pub fn __iris_std_vararg_unpack(pack_ptr: u64, out_args: *mut u64, max_count: usize) -> usize;

    pub fn __iris_std_str_match(s: u64, pat: u64, init: i64) -> u64;
    pub fn __iris_std_str_match_multi(
        s: u64,
        pat: u64,
        init: i64,
        out_caps: *mut u64,
        max_caps: usize,
    ) -> u64;
    pub fn __iris_std_str_char(args: *const u64, n: usize) -> u64;
    pub fn __iris_std_str_gsub(s: u64, pat: u64, repl: u64, max_n: i64, out_count: *mut i64)
    -> u64;
    pub fn __iris_std_str_gmatch_next(state_tbl: u64, out_caps: *mut u64, max_caps: usize) -> u64;
    pub fn __iris_std_lua_load(chunk_str: u64) -> u64;
    pub fn __iris_std_lua_load_exec(closure_ptr: u64) -> u64;
    pub fn __iris_std_str_format(fmt: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u64;
    pub fn __iris_std_str_upper(s: u64) -> u64;
    pub fn __iris_std_str_lower(s: u64) -> u64;
    pub fn __iris_std_sys_type(val: u64) -> u64;
    pub fn __iris_std_str_to_number(val: u64) -> u64;
    pub fn __iris_std_sys_assert(cond: u64, msg: u64) -> u64;

    pub fn __iris_std_str_find(s: u64, pattern: u64, init: i64) -> i64;
    pub fn __iris_std_str_rep(s: u64, n: usize, sep: u64) -> u64;
    pub fn __iris_std_str_reverse(s: u64) -> u64;
    pub fn __iris_std_str_from_int(val: i64) -> u64;
    pub fn __iris_std_str_from_dec(val: f64) -> u64;
    pub fn __iris_std_str_from_any(val: u64) -> u64;

    pub fn __iris_std_io_print_str(s: u64, len: usize);
    pub fn __iris_std_io_print_iris_str(s: u64, suffix: u64);
    pub fn __iris_std_io_println_iris_str(s: u64);
    pub fn __iris_std_io_println_int(n: i64);
    pub fn __iris_std_io_println_dec(d: f64);
    pub fn __iris_std_math_tointeger(v: u64) -> u64;
    pub fn __iris_std_math_ult(m: u64, n: u64) -> u64;
    pub fn __iris_std_math_type(v: u64) -> u64;
    pub fn __iris_std_os_setlocale(locale_str: u64, cat_str: u64) -> u64;
    pub fn __iris_std_io_type(obj: u64) -> u64;
    pub fn __iris_std_io_input(arg: u64) -> u64;
    pub fn __iris_std_io_output(arg: u64) -> u64;
    pub fn __iris_std_io_lines_file(path: u64) -> u64;
    pub fn __iris_std_math_modf_int(x: f64) -> f64;
    pub fn __iris_std_math_modf_frac(x: f64) -> f64;
    pub fn __iris_std_table_move(a1: u64, f: i64, e: i64, t: i64, a2: u64) -> u64;
    pub fn __iris_std_table_set_n(tbl: u64, n: i64);
    pub fn __iris_std_str_packsize(fmt_h: u64) -> i64;
    pub fn __iris_std_str_pack(fmt_h: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> u64;
    pub fn __iris_std_str_unpack(fmt_h: u64, s_h: u64, pos_1based: i64) -> u64;
    pub fn __iris_std_str_dump(fn_ptr: u64) -> u64;
    pub fn __iris_std_utf8_len(s_h: u64, i_1based: i64, j_1based: i64) -> i64;
    pub fn __iris_std_utf8_codepoint(s_h: u64, i_1based: i64) -> i64;
    pub fn __iris_std_utf8_char(cp: u64) -> u64;
    pub fn __iris_std_utf8_offset(s_h: u64, n: i64, i_1based: i64) -> i64;
    pub fn __iris_std_io_flush() -> u64;
    pub fn __iris_std_io_close(file_ptr: u64) -> u64;
    pub fn __iris_std_math_tan(x: f64) -> f64;
    pub fn __iris_std_math_asin(x: f64) -> f64;
    pub fn __iris_std_math_acos(x: f64) -> f64;
    pub fn __iris_std_math_atan(y: f64, x: f64) -> f64;
    pub fn __iris_std_math_exp(x: f64) -> f64;
    pub fn __iris_std_math_log(x: f64, base: f64) -> f64;
    pub fn __iris_std_math_deg(x: f64) -> f64;
    pub fn __iris_std_math_rad(x: f64) -> f64;
    pub fn __iris_std_math_fmod(x: f64, y: f64) -> f64;
    pub fn __iris_std_math_randomseed(seed: i64);
    pub fn __iris_std_math_random() -> f64;
    pub fn __iris_std_math_random_i64(m: i64, n: i64) -> i64;
    pub fn __iris_std_os_difftime(t2: i64, t1: i64) -> f64;
    pub fn __iris_std_os_execute(cmd: u64) -> i64;
    pub fn __iris_std_io_read_fmt(fmt: u64) -> u64;
    pub fn __iris_std_io_read_line(buf: u64, max_len: usize) -> usize;

    pub fn __iris_std_fs_file_open(path: u64, flags: u32) -> i32;
    pub fn __iris_std_fs_file_read(fd: i32, buf: u64, count: usize) -> i64;
    pub fn __iris_std_fs_file_write(fd: i32, buf: u64, count: usize) -> i64;
    pub fn __iris_std_fs_file_close(fd: i32) -> i32;

    pub fn __iris_std_sys_clock_nanos() -> u64;
    pub fn __iris_std_os_clock() -> f64;
    pub fn __iris_std_os_time() -> i64;
    pub fn __iris_std_os_getenv(name: u64) -> u64;
    pub fn __iris_std_os_date(fmt: u64, t: i64) -> u64;
    pub fn __iris_std_os_tmpname() -> u64;
    pub fn __iris_std_os_remove(path: u64) -> u64;
    pub fn __iris_std_os_rename(old_path: u64, new_path: u64) -> u64;
    pub fn __iris_std_io_open(path: u64, mode: u64) -> u64;
    pub fn __iris_std_io_file_write(f_tbl: u64, s: u64) -> u64;
    pub fn __iris_std_io_file_flush(f_tbl: u64);
    pub fn __iris_std_io_file_close(f_tbl: u64) -> u64;
    pub fn __iris_std_io_file_read_line(f_tbl: u64) -> u64;
    pub fn __iris_std_sys_args_count() -> usize;
    pub fn __iris_std_sys_args_get(index: usize) -> u64;
    pub fn __iris_std_sys_exit(code: i32);
    pub fn __iris_std_gpu_init() -> i32;
    pub fn __iris_std_gpu_available() -> i32;
    pub fn __iris_std_gpu_alloc(bytes: u64) -> u64;
    pub fn __iris_std_gpu_free(handle: u64);
    pub fn __iris_std_gpu_copy_to(handle: u64, host_ptr: u64, bytes: u64) -> i32;
    pub fn __iris_std_gpu_copy_from(handle: u64, host_ptr: u64, bytes: u64) -> i32;
    pub fn __iris_std_gpu_launch(
        spirv: *const u8,
        spirv_bytes: u64,
        gx: u32,
        gy: u32,
        gz: u32,
        buf_handle: u64,
    ) -> i32;
    pub fn __iris_std_gpu_wait() -> i32;
}

pub fn get_iris_std_symbols() -> Vec<(&'static str, usize)> {
    vec![
        (
            "__iris_std_math_abs",
            __iris_std_math_abs as *const () as usize,
        ),
        (
            "__iris_std_math_abs_i64",
            __iris_std_math_abs_i64 as *const () as usize,
        ),
        (
            "__iris_std_math_sqrt",
            __iris_std_math_sqrt as *const () as usize,
        ),
        (
            "__iris_std_math_sin",
            __iris_std_math_sin as *const () as usize,
        ),
        (
            "__iris_std_math_cos",
            __iris_std_math_cos as *const () as usize,
        ),
        (
            "__iris_std_math_pow",
            __iris_std_math_pow as *const () as usize,
        ),
        (
            "__iris_std_math_floor",
            __iris_std_math_floor as *const () as usize,
        ),
        (
            "__iris_std_math_ceil",
            __iris_std_math_ceil as *const () as usize,
        ),
        (
            "__iris_std_math_min",
            __iris_std_math_min as *const () as usize,
        ),
        (
            "__iris_std_math_max",
            __iris_std_math_max as *const () as usize,
        ),
        (
            "__iris_std_math_min_i64",
            __iris_std_math_min_i64 as *const () as usize,
        ),
        (
            "__iris_std_math_max_i64",
            __iris_std_math_max_i64 as *const () as usize,
        ),
        (
            "__iris_std_math_fma",
            __iris_std_math_fma as *const () as usize,
        ),
        (
            "__iris_std_arith_add",
            __iris_std_arith_add as *const () as usize,
        ),
        (
            "__iris_std_arith_sub",
            __iris_std_arith_sub as *const () as usize,
        ),
        (
            "__iris_std_arith_mul",
            __iris_std_arith_mul as *const () as usize,
        ),
        (
            "__iris_std_arith_div",
            __iris_std_arith_div as *const () as usize,
        ),
        (
            "__iris_std_arith_idiv",
            __iris_std_arith_idiv as *const () as usize,
        ),
        (
            "__iris_std_arith_mod",
            __iris_std_arith_mod as *const () as usize,
        ),
        ("__iris_std_val_eq", __iris_std_val_eq as *const () as usize),
        ("__iris_std_val_lt", __iris_std_val_lt as *const () as usize),
        ("__iris_std_val_le", __iris_std_val_le as *const () as usize),
        (
            "__iris_std_val_len",
            __iris_std_val_len as *const () as usize,
        ),
        (
            "__iris_std_debug_call_check",
            __iris_std_debug_call_check as *const () as usize,
        ),
        (
            "__iris_std_mem_copy",
            __iris_std_mem_copy as *const () as usize,
        ),
        (
            "__iris_std_mem_set",
            __iris_std_mem_set as *const () as usize,
        ),
        (
            "__iris_std_mem_compare",
            __iris_std_mem_compare as *const () as usize,
        ),
        (
            "__iris_std_stack_alloc",
            __iris_std_stack_alloc as *const () as usize,
        ),
        (
            "__iris_std_stack_top",
            __iris_std_stack_top as *const () as usize,
        ),
        (
            "__iris_std_stack_set_top",
            __iris_std_stack_set_top as *const () as usize,
        ),
        (
            "__iris_std_stack_reset",
            __iris_std_stack_reset as *const () as usize,
        ),
        ("__iris_std_free", __iris_std_free as *const () as usize),
        (
            "__iris_std_region_enter",
            __iris_std_region_enter as *const () as usize,
        ),
        (
            "__iris_std_region_alloc",
            __iris_std_region_alloc as *const () as usize,
        ),
        (
            "__iris_std_region_exit",
            __iris_std_region_exit as *const () as usize,
        ),
        (
            "__iris_std_own_alloc",
            __iris_std_own_alloc as *const () as usize,
        ),
        (
            "__iris_std_own_dup",
            __iris_std_own_dup as *const () as usize,
        ),
        (
            "__iris_std_own_drop",
            __iris_std_own_drop as *const () as usize,
        ),
        (
            "__iris_std_own_reuse",
            __iris_std_own_reuse as *const () as usize,
        ),
        (
            "__iris_std_weak_ref",
            __iris_std_weak_ref as *const () as usize,
        ),
        (
            "__iris_std_weak_load",
            __iris_std_weak_load as *const () as usize,
        ),
        (
            "__iris_std_collect_cycles",
            __iris_std_collect_cycles as *const () as usize,
        ),
        (
            "__iris_std_slab_grow",
            __iris_std_slab_grow as *const () as usize,
        ),
        (
            "__iris_std_tls_slab_grow",
            __iris_std_tls_slab_grow as *const () as usize,
        ),
        (
            "__iris_std_vec_alloc",
            __iris_std_vec_alloc as *const () as usize,
        ),
        (
            "__iris_std_vec_push",
            __iris_std_vec_push as *const () as usize,
        ),
        (
            "__iris_std_vec_pop",
            __iris_std_vec_pop as *const () as usize,
        ),
        (
            "__iris_std_vec_get",
            __iris_std_vec_get as *const () as usize,
        ),
        (
            "__iris_std_vec_set",
            __iris_std_vec_set as *const () as usize,
        ),
        (
            "__iris_std_vec_len",
            __iris_std_vec_len as *const () as usize,
        ),
        (
            "__iris_std_str_alloc",
            __iris_std_str_alloc as *const () as usize,
        ),
        (
            "__iris_std_str_concat",
            __iris_std_str_concat as *const () as usize,
        ),
        (
            "__iris_std_str_concat_n",
            __iris_std_str_concat_n as *const () as usize,
        ),
        (
            "__iris_std_str_sub",
            __iris_std_str_sub as *const () as usize,
        ),
        (
            "__iris_std_str_byte_at",
            __iris_std_str_byte_at as *const () as usize,
        ),
        (
            "__iris_std_str_cmp",
            __iris_std_str_cmp as *const () as usize,
        ),
        (
            "__iris_std_str_len",
            __iris_std_str_len as *const () as usize,
        ),
        (
            "__iris_std_str_bytes",
            __iris_std_str_bytes as *const () as usize,
        ),
        (
            "__iris_std_map_alloc",
            __iris_std_map_alloc as *const () as usize,
        ),
        (
            "__iris_std_map_set",
            __iris_std_map_set as *const () as usize,
        ),
        (
            "__iris_std_map_get",
            __iris_std_map_get as *const () as usize,
        ),
        (
            "__iris_std_map_has",
            __iris_std_map_has as *const () as usize,
        ),
        (
            "__iris_std_table_alloc",
            __iris_std_table_alloc as *const () as usize,
        ),
        (
            "__iris_std_table_set_metatable",
            __iris_std_table_set_metatable as *const () as usize,
        ),
        (
            "__iris_std_table_get_metatable",
            __iris_std_table_get_metatable as *const () as usize,
        ),
        (
            "__iris_std_table_set",
            __iris_std_table_set as *const () as usize,
        ),
        (
            "__iris_std_table_get",
            __iris_std_table_get as *const () as usize,
        ),
        (
            "__iris_std_table_get_any",
            __iris_std_table_get_any as *const () as usize,
        ),
        (
            "__iris_std_table_set_any",
            __iris_std_table_set_any as *const () as usize,
        ),
        (
            "__iris_std_table_ensure_arr",
            __iris_std_table_ensure_arr as *const () as usize,
        ),
        (
            "__iris_std_table_ensure_arr_w",
            __iris_std_table_ensure_arr_w as *const () as usize,
        ),
        (
            "__iris_std_table_set_arr_len",
            __iris_std_table_set_arr_len as *const () as usize,
        ),
        (
            "__iris_std_table_concat",
            __iris_std_table_concat as *const () as usize,
        ),
        (
            "__iris_std_table_unpack",
            __iris_std_table_unpack as *const () as usize,
        ),
        (
            "__iris_std_table_sort",
            __iris_std_table_sort as *const () as usize,
        ),
        (
            "__iris_std_table_has",
            __iris_std_table_has as *const () as usize,
        ),
        (
            "__iris_std_table_raw_get",
            __iris_std_table_raw_get as *const () as usize,
        ),
        (
            "__iris_std_table_raw_set",
            __iris_std_table_raw_set as *const () as usize,
        ),
        (
            "__iris_std_table_dispatch_mmbin",
            __iris_std_table_dispatch_mmbin as *const () as usize,
        ),
        (
            "__iris_std_table_inext",
            __iris_std_table_inext as *const () as usize,
        ),
        (
            "__iris_std_table_next",
            __iris_std_table_next as *const () as usize,
        ),
        (
            "__iris_std_vararg_pack",
            __iris_std_vararg_pack as *const () as usize,
        ),
        (
            "__iris_std_vararg_unpack",
            __iris_std_vararg_unpack as *const () as usize,
        ),
        (
            "__iris_std_str_match",
            __iris_std_str_match as *const () as usize,
        ),
        (
            "__iris_std_str_match_multi",
            __iris_std_str_match_multi as *const () as usize,
        ),
        (
            "__iris_std_str_char",
            __iris_std_str_char as *const () as usize,
        ),
        (
            "__iris_std_str_gsub",
            __iris_std_str_gsub as *const () as usize,
        ),
        (
            "__iris_std_str_gmatch_next",
            __iris_std_str_gmatch_next as *const () as usize,
        ),
        (
            "__iris_std_lua_load",
            __iris_std_lua_load as *const () as usize,
        ),
        (
            "__iris_std_lua_load_exec",
            __iris_std_lua_load_exec as *const () as usize,
        ),
        (
            "__iris_std_str_format",
            __iris_std_str_format as *const () as usize,
        ),
        (
            "__iris_std_str_upper",
            __iris_std_str_upper as *const () as usize,
        ),
        (
            "__iris_std_str_lower",
            __iris_std_str_lower as *const () as usize,
        ),
        (
            "__iris_std_sys_type",
            __iris_std_sys_type as *const () as usize,
        ),
        (
            "__iris_std_str_to_number",
            __iris_std_str_to_number as *const () as usize,
        ),
        (
            "__iris_std_sys_assert",
            __iris_std_sys_assert as *const () as usize,
        ),
        (
            "__iris_std_str_find",
            __iris_std_str_find as *const () as usize,
        ),
        (
            "__iris_std_str_rep",
            __iris_std_str_rep as *const () as usize,
        ),
        (
            "__iris_std_str_reverse",
            __iris_std_str_reverse as *const () as usize,
        ),
        (
            "__iris_std_str_from_int",
            __iris_std_str_from_int as *const () as usize,
        ),
        (
            "__iris_std_str_from_dec",
            __iris_std_str_from_dec as *const () as usize,
        ),
        (
            "__iris_std_str_from_any",
            __iris_std_str_from_any as *const () as usize,
        ),
        (
            "__iris_std_io_print_str",
            __iris_std_io_print_str as *const () as usize,
        ),
        (
            "__iris_std_io_print_iris_str",
            __iris_std_io_print_iris_str as *const () as usize,
        ),
        (
            "__iris_std_io_println_iris_str",
            __iris_std_io_println_iris_str as *const () as usize,
        ),
        (
            "__iris_std_io_println_int",
            __iris_std_io_println_int as *const () as usize,
        ),
        (
            "__iris_std_io_println_dec",
            __iris_std_io_println_dec as *const () as usize,
        ),
        (
            "__iris_std_math_tointeger",
            __iris_std_math_tointeger as *const () as usize,
        ),
        (
            "__iris_std_math_ult",
            __iris_std_math_ult as *const () as usize,
        ),
        (
            "__iris_std_math_type",
            __iris_std_math_type as *const () as usize,
        ),
        (
            "__iris_std_os_setlocale",
            __iris_std_os_setlocale as *const () as usize,
        ),
        (
            "__iris_std_io_type",
            __iris_std_io_type as *const () as usize,
        ),
        (
            "__iris_std_io_input",
            __iris_std_io_input as *const () as usize,
        ),
        (
            "__iris_std_io_output",
            __iris_std_io_output as *const () as usize,
        ),
        (
            "__iris_std_io_lines_file",
            __iris_std_io_lines_file as *const () as usize,
        ),
        (
            "__iris_std_math_modf_int",
            __iris_std_math_modf_int as *const () as usize,
        ),
        (
            "__iris_std_math_modf_frac",
            __iris_std_math_modf_frac as *const () as usize,
        ),
        (
            "__iris_std_table_move",
            __iris_std_table_move as *const () as usize,
        ),
        (
            "__iris_std_table_set_n",
            __iris_std_table_set_n as *const () as usize,
        ),
        (
            "__iris_std_str_packsize",
            __iris_std_str_packsize as *const () as usize,
        ),
        (
            "__iris_std_str_pack",
            __iris_std_str_pack as *const () as usize,
        ),
        (
            "__iris_std_str_unpack",
            __iris_std_str_unpack as *const () as usize,
        ),
        (
            "__iris_std_str_dump",
            __iris_std_str_dump as *const () as usize,
        ),
        (
            "__iris_std_utf8_len",
            __iris_std_utf8_len as *const () as usize,
        ),
        (
            "__iris_std_utf8_codepoint",
            __iris_std_utf8_codepoint as *const () as usize,
        ),
        (
            "__iris_std_utf8_char",
            __iris_std_utf8_char as *const () as usize,
        ),
        (
            "__iris_std_utf8_offset",
            __iris_std_utf8_offset as *const () as usize,
        ),
        (
            "__iris_std_io_flush",
            __iris_std_io_flush as *const () as usize,
        ),
        (
            "__iris_std_io_close",
            __iris_std_io_close as *const () as usize,
        ),
        (
            "__iris_std_math_tan",
            __iris_std_math_tan as *const () as usize,
        ),
        (
            "__iris_std_math_asin",
            __iris_std_math_asin as *const () as usize,
        ),
        (
            "__iris_std_math_acos",
            __iris_std_math_acos as *const () as usize,
        ),
        (
            "__iris_std_math_atan",
            __iris_std_math_atan as *const () as usize,
        ),
        (
            "__iris_std_math_exp",
            __iris_std_math_exp as *const () as usize,
        ),
        (
            "__iris_std_math_log",
            __iris_std_math_log as *const () as usize,
        ),
        (
            "__iris_std_math_deg",
            __iris_std_math_deg as *const () as usize,
        ),
        (
            "__iris_std_math_rad",
            __iris_std_math_rad as *const () as usize,
        ),
        (
            "__iris_std_math_fmod",
            __iris_std_math_fmod as *const () as usize,
        ),
        (
            "__iris_std_math_randomseed",
            __iris_std_math_randomseed as *const () as usize,
        ),
        (
            "__iris_std_math_random",
            __iris_std_math_random as *const () as usize,
        ),
        (
            "__iris_std_math_random_i64",
            __iris_std_math_random_i64 as *const () as usize,
        ),
        (
            "__iris_std_os_difftime",
            __iris_std_os_difftime as *const () as usize,
        ),
        (
            "__iris_std_os_execute",
            __iris_std_os_execute as *const () as usize,
        ),
        (
            "__iris_std_io_read_fmt",
            __iris_std_io_read_fmt as *const () as usize,
        ),
        (
            "__iris_std_io_read_line",
            __iris_std_io_read_line as *const () as usize,
        ),
        (
            "__iris_std_fs_file_open",
            __iris_std_fs_file_open as *const () as usize,
        ),
        (
            "__iris_std_fs_file_read",
            __iris_std_fs_file_read as *const () as usize,
        ),
        (
            "__iris_std_fs_file_write",
            __iris_std_fs_file_write as *const () as usize,
        ),
        (
            "__iris_std_fs_file_close",
            __iris_std_fs_file_close as *const () as usize,
        ),
        (
            "__iris_std_sys_clock_nanos",
            __iris_std_sys_clock_nanos as *const () as usize,
        ),
        (
            "__iris_std_os_clock",
            __iris_std_os_clock as *const () as usize,
        ),
        (
            "__iris_std_os_time",
            __iris_std_os_time as *const () as usize,
        ),
        (
            "__iris_std_os_getenv",
            __iris_std_os_getenv as *const () as usize,
        ),
        (
            "__iris_std_os_date",
            __iris_std_os_date as *const () as usize,
        ),
        (
            "__iris_std_os_tmpname",
            __iris_std_os_tmpname as *const () as usize,
        ),
        (
            "__iris_std_os_remove",
            __iris_std_os_remove as *const () as usize,
        ),
        (
            "__iris_std_os_rename",
            __iris_std_os_rename as *const () as usize,
        ),
        (
            "__iris_std_io_open",
            __iris_std_io_open as *const () as usize,
        ),
        (
            "__iris_std_io_file_write",
            __iris_std_io_file_write as *const () as usize,
        ),
        (
            "__iris_std_io_file_flush",
            __iris_std_io_file_flush as *const () as usize,
        ),
        (
            "__iris_std_io_file_close",
            __iris_std_io_file_close as *const () as usize,
        ),
        (
            "__iris_std_io_file_read_line",
            __iris_std_io_file_read_line as *const () as usize,
        ),
        (
            "__iris_std_sys_args_count",
            __iris_std_sys_args_count as *const () as usize,
        ),
        (
            "__iris_std_sys_args_get",
            __iris_std_sys_args_get as *const () as usize,
        ),
        (
            "__iris_std_sys_exit",
            __iris_std_sys_exit as *const () as usize,
        ),
    ]
}
