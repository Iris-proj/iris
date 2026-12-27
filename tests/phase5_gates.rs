use inkwell::context::Context;
use iris::builder::compiler::RuntimeFunctionCompiler;
use iris::builder::paper::Paper;
use iris::builder::part::{
    BinaryOperationType, IntegerCalculateType, IntegerComparisonType, Part, Size,
    OWN_FLAG_ACYCLIC, OWN_FLAG_CYCLE_CAPABLE, OWN_FLAG_THREAD_SHARED, OWN_FLAG_UNIQUE,
};
use iris::iris_std::{
    __iris_std_collect_cycles, __iris_std_own_alloc, __iris_std_own_drop, __iris_std_own_dup,
    __iris_std_own_reuse, __iris_std_region_alloc, __iris_std_region_enter,
    __iris_std_region_exit,
};
use iris::vm::engine::IrisEngine;
use iris::vm::value::Value;
use std::sync::Arc;
use std::time::Instant;

fn build_arithmetic_loop_paper(n: i64) -> Paper {
    Paper::new(
        format!("Gate1Loop_{}", n),
        vec![
            Part::Integer(Size::S64, 0, false),
            Part::StoreLocal("acc".to_string()),
            Part::Integer(Size::S64, 0, false),
            Part::StoreLocal("i".to_string()),
            Part::Label("loop_start".to_string()),
            Part::PushLocal("i".to_string()),
            Part::Integer(Size::S64, n as u64, false),
            Part::ComparisonInteger(IntegerComparisonType::Less, false, true),
            Part::JumpIfFalse("loop_end".to_string()),
            Part::PushLocal("acc".to_string()),
            Part::PushLocal("i".to_string()),
            Part::Integer(Size::S64, 3, false),
            Part::CalculateInteger(Size::S64, IntegerCalculateType::Mul),
            Part::CalculateInteger(Size::S64, IntegerCalculateType::Add),
            Part::PushLocal("i".to_string()),
            Part::Integer(Size::S64, 255, false),
            Part::BinaryOperation(BinaryOperationType::And),
            Part::BinaryOperation(BinaryOperationType::Xor),
            Part::StoreLocal("acc".to_string()),
            Part::PushLocal("i".to_string()),
            Part::Integer(Size::S64, 1, false),
            Part::CalculateInteger(Size::S64, IntegerCalculateType::Add),
            Part::StoreLocal("i".to_string()),
            Part::Jump("loop_start".to_string()),
            Part::Label("loop_end".to_string()),
            Part::PushLocal("acc".to_string()),
            Part::ReturnInteger,
        ],
    )
}

#[test]
fn gate1_compute_jit_vs_rust_10m() {
    let n: i64 = 10_000_000;
    let paper = build_arithmetic_loop_paper(n);

    let context = Context::create();
    let module = context.create_module("gate1_10m");
    let rfc = RuntimeFunctionCompiler::new(&context, module);
    let ee = rfc
        .module
        .create_jit_execution_engine(inkwell::OptimizationLevel::Aggressive)
        .expect("JIT engine failed");
    rfc.setup_ee(&ee);

    let t_compile = Instant::now();
    let compiled = rfc.jit_compile(paper, &ee).expect("JIT compile failed");
    let compile_time = t_compile.elapsed();

    let mut vm = IrisEngine::new();
    let t_jit = Instant::now();
    unsafe {
        compiled.call(&mut vm);
    }
    let jit_exec_time = t_jit.elapsed();
    let iris_val = match vm.stack.pop() {
        Some(Value::I64(v)) => v,
        other => panic!("Unexpected JIT result: {:?}", other),
    };

    let t_rust = Instant::now();
    let mut acc: i64 = 0;
    for i in 0..n {
        acc = std::hint::black_box((acc.wrapping_add(i.wrapping_mul(3))) ^ (i & 255));
    }
    let rust_exec_time = t_rust.elapsed();

    assert_eq!(iris_val, acc);
    println!(
        "[Gate 1] 10M loop: Rust={:?} | Iris JIT compile={:?}, exec={:?} | result={}",
        rust_exec_time, compile_time, jit_exec_time, iris_val
    );
}

#[test]
fn gate2_memory_churn_1m_region_and_reuse() {
    let iters = 1_000_000usize;

    let t_region = Instant::now();
    unsafe {
        for _ in 0..iters {
            __iris_std_region_enter(0);
            let p = __iris_std_region_alloc(0, 64, 8);
            assert_ne!(p, 0);
            std::ptr::write_volatile(p as *mut u64, 42);
            __iris_std_region_exit(0);
        }
    }
    let region_time = t_region.elapsed();

    let t_reuse = Instant::now();
    unsafe {
        let mut p = __iris_std_own_alloc(1, OWN_FLAG_ACYCLIC | OWN_FLAG_UNIQUE, 64);
        assert_ne!(p, 0);
        for i in 0..iters {
            let next = __iris_std_own_reuse(p, 1, OWN_FLAG_ACYCLIC | OWN_FLAG_UNIQUE, 64);
            assert_eq!(next, p);
            std::ptr::write_volatile(next as *mut u64, i as u64);
            p = next;
        }
        __iris_std_own_drop(p);
    }
    let reuse_time = t_reuse.elapsed();

    
    unsafe {
        let c = __iris_std_own_alloc(2, OWN_FLAG_CYCLE_CAPABLE, 32);
        assert_ne!(c, 0);
        __iris_std_own_dup(c);
        __iris_std_own_drop(c);
        __iris_std_own_drop(c);
        let _ = __iris_std_collect_cycles();
    }

    let t_box = Instant::now();
    for i in 0..iters {
        let b = std::hint::black_box(Box::new([i as u64; 8]));
        std::hint::black_box(b[0]);
    }
    let box_time = t_box.elapsed();

    println!(
        "[Gate 2] 1M churn: Region={:?} | OwnReuse={:?} | Rust Box={:?}",
        region_time, reuse_time, box_time
    );
}

#[test]
fn gate3_concurrency_shared_and_thread_safety_check() {
    let unsafe_paper = Paper::new(
        "UnsafeKernelCapture",
        vec![Part::KernelLaunch {
            name: "bad".to_string(),
            grid_dim: (1, 1, 1),
            block_dim: (4, 1, 1),
            body: vec![
                Part::Integer(Size::S64, 32, false),
                Part::OwnAlloc {
                    class_id: 1,
                    flags: OWN_FLAG_ACYCLIC,
                },
                Part::OwnDrop,
                Part::ReturnVoid,
            ],
        }],
    );
    assert!(unsafe_paper.verify_thread_safety().is_err());

    let safe_kernel = Paper::new(
        "SafeParallelKernel",
        vec![
            Part::PushLocal("global_id".to_string()),
            Part::Integer(Size::S64, 2, false),
            Part::CalculateInteger(Size::S64, IntegerCalculateType::Mul),
            Part::ReturnInteger,
        ],
    );
    assert!(safe_kernel.verify_thread_safety().is_ok());

    let context = Context::create();
    let module = context.create_module("gate3_par");
    let rfc = RuntimeFunctionCompiler::new(&context, module);
    let ee = rfc
        .module
        .create_jit_execution_engine(inkwell::OptimizationLevel::Aggressive)
        .expect("JIT engine failed");
    rfc.setup_ee(&ee);

    let shared = Arc::new(vec![0u8; 4096]);
    let res = safe_kernel
        .run_cpu_parallel_with_shared(&rfc, &ee, (4, 1, 1), (64, 1, 1), &[shared])
        .expect("parallel run failed");
    assert_eq!(res.total_threads_executed, 256);
    assert_eq!(res.return_values[0], Some(0));
    assert_eq!(res.return_values[127], Some(254));
    assert_eq!(res.return_values[255], Some(510));

    
    let shared_own_paper = Paper::new(
        "SafeSharedOwn",
        vec![Part::KernelLaunch {
            name: "ok".to_string(),
            grid_dim: (1, 1, 1),
            block_dim: (4, 1, 1),
            body: vec![
                Part::Integer(Size::S64, 32, false),
                Part::OwnAlloc {
                    class_id: 1,
                    flags: OWN_FLAG_ACYCLIC | OWN_FLAG_THREAD_SHARED,
                },
                Part::OwnDrop,
                Part::ReturnVoid,
            ],
        }],
    );
    assert!(shared_own_paper.verify_thread_safety().is_ok());
}

#[test]
fn gate4_differential_120_papers_vm_vs_jit() {
    let ops = [
        IntegerCalculateType::Add,
        IntegerCalculateType::Sub,
        IntegerCalculateType::Mul,
    ];

    let context = Context::create();
    let module = context.create_module("gate4_diff");
    let rfc = RuntimeFunctionCompiler::new(&context, module);
    let ee = rfc
        .module
        .create_jit_execution_engine(inkwell::OptimizationLevel::Default)
        .expect("JIT engine failed");
    rfc.setup_ee(&ee);

    let mut papers = Vec::new();
    for a in 1i64..=10 {
        for b in 1i64..=4 {
            for (op_idx, &op) in ops.iter().enumerate() {
                papers.push(Paper::new(
                    format!("Diff_{}_{}_{}", a, b, op_idx),
                    vec![
                        Part::Integer(Size::S64, a as u64, false),
                        Part::Integer(Size::S64, b as u64, false),
                        Part::CalculateInteger(Size::S64, op),
                        Part::ReturnInteger,
                    ],
                ));
            }
        }
    }

    
    for paper in &papers {
        assert!(
            rfc.compile_paper_function(paper).is_some(),
            "Failed to compile {}",
            paper.name
        );
    }

    let mut checked = 0usize;
    for paper in &papers {
        let mut vm = IrisEngine::new();
        let vm_val = match paper.run_vm(&mut vm).expect("VM failed") {
            Some(Value::I64(v)) => v,
            other => panic!("Unexpected VM value for {}: {:?}", paper.name, other),
        };
        let jit_val = paper
            .run_cpu(&rfc, &ee)
            .expect("JIT failed")
            .expect("JIT returned None");
        assert_eq!(vm_val, jit_val, "Mismatch on {}", paper.name);
        checked += 1;
    }
    assert!(checked >= 100);
    println!("[Gate 4] Differential VM vs JIT: {}/{} matched identically", checked, checked);
}
