use argh::FromArgs;
use inkwell::targets::{CodeModel, RelocMode};
use inkwell::OptimizationLevel;
use iris::builder::native::NativeOutputFormat;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(description = "Iris CLI")]
pub(crate) struct IrisCli {
    #[argh(switch, short = 'v', description = "show version")]
    pub(crate) version: bool,

    #[argh(subcommand)]
    pub(crate) command: Option<Command>,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand)]
pub(crate) enum Command {
    Build(BuildCmd),
    Run(RunCmd),
    Check(CheckCmd),
    New(NewCmd),
    Lang(LangCmd),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OptLevel {
    None,
    Less,
    Default,
    Aggressive,
}

impl FromStr for OptLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "0" | "none" => Ok(Self::None),
            "1" | "less" => Ok(Self::Less),
            "2" | "default" => Ok(Self::Default),
            "3" | "aggressive" => Ok(Self::Aggressive),
            _ => Err(format!("unknown optimization level '{s}', expected 0..=3")),
        }
    }
}

impl From<OptLevel> for OptimizationLevel {
    fn from(opt: OptLevel) -> Self {
        match opt {
            OptLevel::None => OptimizationLevel::None,
            OptLevel::Less => OptimizationLevel::Less,
            OptLevel::Default => OptimizationLevel::Default,
            OptLevel::Aggressive => OptimizationLevel::Aggressive,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EmitFormat {
    Exe,
    Obj,
    Asm,
    Bc,
    Ll,
}

impl FromStr for EmitFormat {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "exe" => Ok(Self::Exe),
            "obj" => Ok(Self::Obj),
            "asm" => Ok(Self::Asm),
            "bc" => Ok(Self::Bc),
            "ll" => Ok(Self::Ll),
            _ => Err(format!("unknown emit format '{s}', expected: exe, obj, asm, bc, ll")),
        }
    }
}

impl From<EmitFormat> for NativeOutputFormat {
    fn from(fmt: EmitFormat) -> Self {
        match fmt {
            EmitFormat::Exe => NativeOutputFormat::Executable,
            EmitFormat::Obj => NativeOutputFormat::Object,
            EmitFormat::Asm => NativeOutputFormat::Assembly,
            EmitFormat::Bc => NativeOutputFormat::Bitcode,
            EmitFormat::Ll => NativeOutputFormat::LlvmIr,
        }
    }
}

impl fmt::Display for EmitFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exe => write!(f, "exe"),
            Self::Obj => write!(f, "obj"),
            Self::Asm => write!(f, "asm"),
            Self::Bc => write!(f, "bc"),
            Self::Ll => write!(f, "ll"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetKind {
    Native,
    Vm,
    Cpu,
    Gpu,
}

impl FromStr for TargetKind {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "native" => Ok(Self::Native),
            "vm" => Ok(Self::Vm),
            "cpu" => Ok(Self::Cpu),
            "gpu" => Ok(Self::Gpu),
            _ => Err(format!("unknown target '{s}', expected: native, vm, cpu, gpu")),
        }
    }
}

impl fmt::Display for TargetKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Native => write!(f, "native"),
            Self::Vm => write!(f, "vm"),
            Self::Cpu => write!(f, "cpu"),
            Self::Gpu => write!(f, "gpu"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RelocKind {
    Pic,
    Static,
    DynamicNoPic,
}

impl FromStr for RelocKind {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pic" => Ok(Self::Pic),
            "static" => Ok(Self::Static),
            "dynamic-no-pic" => Ok(Self::DynamicNoPic),
            _ => Err(format!("unknown reloc model '{s}', expected: pic, static, dynamic-no-pic")),
        }
    }
}

impl From<RelocKind> for RelocMode {
    fn from(kind: RelocKind) -> Self {
        match kind {
            RelocKind::Pic => RelocMode::PIC,
            RelocKind::Static => RelocMode::Static,
            RelocKind::DynamicNoPic => RelocMode::DynamicNoPic,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodeModelKind {
    Default,
    Small,
    Kernel,
    Medium,
    Large,
}

impl FromStr for CodeModelKind {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "default" => Ok(Self::Default),
            "small" => Ok(Self::Small),
            "kernel" => Ok(Self::Kernel),
            "medium" => Ok(Self::Medium),
            "large" => Ok(Self::Large),
            _ => Err(format!("unknown code model '{s}', expected: default, small, kernel, medium, large")),
        }
    }
}

impl From<CodeModelKind> for CodeModel {
    fn from(kind: CodeModelKind) -> Self {
        match kind {
            CodeModelKind::Default => CodeModel::Default,
            CodeModelKind::Small => CodeModel::Small,
            CodeModelKind::Kernel => CodeModel::Kernel,
            CodeModelKind::Medium => CodeModel::Medium,
            CodeModelKind::Large => CodeModel::Large,
        }
    }
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "build", description = "compile Iris program to native targets")]
pub(crate) struct BuildCmd {
    #[argh(positional, description = "path to input .paper file (defaults to iris.toml entry)")]
    pub(crate) input: Option<PathBuf>,

    #[argh(option, short = 'o', description = "output file path")]
    pub(crate) output: Option<PathBuf>,

    #[argh(
        option,
        default = "EmitFormat::Exe",
        description = "output format: exe, obj, asm, bc, ll (default: exe)"
    )]
    pub(crate) emit: EmitFormat,

    #[argh(
        option,
        short = 'O',
        default = "OptLevel::Default",
        description = "optimization level: 0, 1, 2, 3 (default: 2)"
    )]
    pub(crate) opt: OptLevel,

    #[argh(option, description = "target architecture triple (defaults to host)")]
    pub(crate) target_triple: Option<String>,

    #[argh(option, description = "target CPU architecture")]
    pub(crate) cpu: Option<String>,

    #[argh(option, description = "target CPU features list")]
    pub(crate) features: Option<String>,

    #[argh(option, description = "relocation mode: pic, static, dynamic-no-pic")]
    pub(crate) reloc: Option<RelocKind>,

    #[argh(option, description = "code model: default, small, kernel, medium, large")]
    pub(crate) code_model: Option<CodeModelKind>,

    #[argh(option, description = "custom linker executable name or path")]
    pub(crate) linker: Option<String>,

    #[argh(switch, description = "pure AOT compilation without VM engine structs, VM calls, or global mappings")]
    pub(crate) pure: bool,

    #[argh(switch, short = 'q', description = "quiet mode, suppress progress logs")]
    pub(crate) quiet: bool,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "run", description = "execute Iris program")]
pub(crate) struct RunCmd {
    #[argh(positional, description = "path to input file (.paper or .ic; defaults to iris.toml entry)")]
    pub(crate) input: Option<PathBuf>,

    #[argh(
        option,
        description = "execution target: native, vm, cpu, gpu (default: native for .paper, plugin default otherwise)"
    )]
    pub(crate) target: Option<TargetKind>,

    #[argh(
        option,
        short = 'O',
        default = "OptLevel::Default",
        description = "optimization level for native/cpu: 0, 1, 2, 3 (default: 2)"
    )]
    pub(crate) opt: OptLevel,

    #[argh(switch, short = 'q', description = "quiet mode, suppress execution status logs")]
    pub(crate) quiet: bool,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "check", description = "parse and check a source file")]
pub(crate) struct CheckCmd {
    #[argh(positional, description = "path to input source file (defaults to iris.toml entry)")]
    pub(crate) input: Option<PathBuf>,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "new", description = "create a new Iris project with iris.toml")]
pub(crate) struct NewCmd {
    #[argh(positional, description = "project directory name")]
    pub(crate) name: String,

    #[argh(option, short = 't', description = "project template name")]
    pub(crate) template: Option<String>,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "lang", description = "manage custom language frontends")]
pub(crate) struct LangCmd {
    #[argh(subcommand)]
    pub(crate) action: LangAction,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand)]
pub(crate) enum LangAction {
    Add(LangAddCmd),
    List(LangListCmd),
    Remove(LangRemoveCmd),
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "add", description = "register a custom language compiler for a file extension")]
pub(crate) struct LangAddCmd {
    #[argh(positional, description = "file extension (e.g. lua)")]
    pub(crate) ext: String,
    #[argh(positional, description = "compiler command or path (e.g. luapaper)")]
    pub(crate) compiler: String,
}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "list", description = "list registered custom languages")]
pub(crate) struct LangListCmd {}

#[derive(FromArgs, PartialEq, Eq, Debug)]
#[argh(subcommand, name = "remove", description = "remove a registered custom language")]
pub(crate) struct LangRemoveCmd {
    #[argh(positional, description = "file extension to remove")]
    pub(crate) ext: String,
}
