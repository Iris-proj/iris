# Iris: Multi-Layer Execution Engine & Compiler

**Iris** is a multi-tier runtime engine, ahead-of-time (AOT) compiler, and virtual machine written in Rust. Designed around a "write once, run anywhere" philosophy, Iris enables language designers and systems developers to target diverse execution backends—from bytecode interpreters to CPU JIT, native binary generation, and hardware GPU compute—using a unified intermediate representation (IR).

<p align="center">
  <img width="525" height="175" alt="The Iris Runtime Environment" src="images/IrisBnr.png" />
</p>

---

## Architecture Overview

Iris bridges high-level language front-ends and heterogeneous hardware execution models through an intermediate construct known as **Paper** composed of modular execution **Parts**.

```mermaid
flowchart TD
    subgraph Frontend["Language Frontends & IR Builders"]
        Source["Source Code / AST"] --> Paper["Paper IR (Parts & Metadata)"]
        Source --> BytecodeGen["Bytecode / Chunks (.ic)"]
    end

    subgraph IR["Unified Iris IR"]
        Paper
    end

    subgraph ExecutionTargets["Multi-Layer Execution Targets"]
        Paper -->|Interpret| VM["Iris VM (Stack Interpreter)"]
        Paper -->|JIT Compile| CPU["LLVM CPU JIT Engine"]
        Paper -->|Parallel JIT| CPUP["Multithreaded CPU Parallel"]
        Paper -->|Dispatch Compute| GPU["MLIR > Vulkan Compute & GPU Simulator"]
        Paper -->|AOT Compile| Native["Native Compiler (LLVM Backend)"]
    end

    subgraph OutputArtifacts["Target Artifacts & Formats"]
        Native --> Exe["Standalone Executable (ELF / Mach-O / PE)"]
        Native --> Obj["Object File (.o)"]
        Native --> Asm["Assembly (.s)"]
        Native --> BC["LLVM Bitcode (.bc)"]
        Native --> LL["LLVM IR (.ll)"]
    end
```

---

## Execution Layers in Detail

| Execution Target | Backend                 | Description                                                                                           |
| :--------------- | :---------------------- | :---------------------------------------------------------------------------------------------------- |
| **`vm`**         | Stack-based Interpreter | Fast startup, portable execution, deep runtime inspection.                                            |
| **`cpu`**        | LLVM JIT                | Compiles Iris Papers directly to host machine code on the fly for heavy arithmetic workloads.         |
| **`gpu`**        | MLIR > Vulkan           | Dispatches compute workloads across 3D grids and thread blocks using MLIR & Vulkan compute pipelines. |
| **`native`**     | LLVM AOT                | Emits standalone executables.                                                                         |

---

## Installation & Prerequisites

### Requirements

- **Rust** (Edition 2021, MSRV 1.70+)
- **LLVM** (v22 or compatible with `llvm-sys` / `inkwell`)
- **Vulkan SDK** (Optional, required for hardware GPU compute dispatch via `ash`)
- Standard C compiler / linker (`cc`, `clang`, or `gcc`) for linking native executables

### Building from Source

```bash
git clone https://github.com/Iris-proj/iris.git
cd iris
cargo build --release
```

The compiled CLI binary will be available at `target/release/iris`.

---

## Command Line Interface (CLI)

```bash
Iris v0.2.2
Usage: iris <command> [<args>]

Commands:
  build    compile Iris program to native targets
  run      execute Iris program
  lang     manage custom language frontends
  
Run 'iris --help' for full details.
```
---

## Rust API Usage

You can use Iris directly as a Rust library in your custom language runtime or compiler backend.

```rust
use iris::builder::paper::{Paper, ExecutionTarget};
use iris::builder::part::{Part, Size, IntegerCalculateType};
use iris::vm::engine::IrisEngine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paper = Paper::new("SimpleAdd", vec![
        Part::Integer(Size::S32, 25, false),
        Part::Integer(Size::S32, 17, false),
        Part::CalculateInteger(Size::S32, IntegerCalculateType::Add),
        Part::ReturnInteger,
    ]);

    let mut vm = IrisEngine::new();
    let vm_res = paper.run_vm(&mut vm)?;
    println!("Result from VM: {:?}", vm_res);

    paper.build_native_executable("target/simple_add", inkwell::OptimizationLevel::Aggressive)?;

    Ok(())
}
```

---

## License

Iris is licensed under the GPL-3.0 License. See the [LICENSE](LICENSE) file for details.
