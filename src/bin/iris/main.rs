mod build_cmd;
mod check_cmd;
mod cli;
mod lang;
mod manifest;
mod new_cmd;
mod run_cmd;
mod style;

use argh::FromArgs;
use build_cmd::execute_build;
use check_cmd::execute_check;
use cli::{Command, IrisCli};
use lang::execute_lang;
use new_cmd::execute_new;
use run_cmd::execute_run;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && (args[1] == "--version" || args[1] == "-V") {
        println!("{} {}", style::bold_cyan("iris"), env!("CARGO_PKG_VERSION"));
        return;
    }

    let cmd_name = args.first().map(|s| s.as_str()).unwrap_or("iris");

    let tail = &args[1..];
    let (cli_tail, extra_args) = if let Some(sep) = tail.iter().position(|a| a == "--") {
        (&tail[..sep], &tail[sep + 1..])
    } else {
        (tail, &[][..])
    };

    let normalized_args: Vec<String> = cli_tail
        .iter()
        .map(|arg| {
            if arg == "-h" {
                "--help".to_string()
            } else {
                arg.clone()
            }
        })
        .collect();
    let cmd_slices: Vec<&str> = normalized_args.iter().map(|s| s.as_str()).collect();

    let cli = match IrisCli::from_args(&[cmd_name], &cmd_slices) {
        Ok(cli) => cli,
        Err(early_exit) => {
            let colored = style::colorize_help(&early_exit.output);
            if early_exit.status.is_ok() {
                print!("{colored}");
                std::process::exit(0);
            } else {
                eprint!("{colored}");
                std::process::exit(1);
            }
        }
    };

    if cli.version {
        println!("{} {}", style::bold_cyan("iris"), env!("CARGO_PKG_VERSION"));
        return;
    }

    let res = match cli.command {
        Some(Command::Build(build)) => execute_build(build, extra_args),
        Some(Command::Run(run)) => execute_run(run, extra_args),
        Some(Command::Check(check)) => execute_check(check, extra_args),
        Some(Command::New(new_cmd)) => execute_new(new_cmd),
        Some(Command::Lang(lang)) => execute_lang(lang),
        None => {
            println!(
                "{} v{}",
                style::bold_cyan("Iris"),
                env!("CARGO_PKG_VERSION")
            );
            println!(
                "{}: {} <command> [<args>]\n",
                style::bold("Usage"),
                style::cyan("iris")
            );
            println!(
                "{}:\n  {}    {}\n  {}      {}\n  {}    {}\n  {}      {}\n  {}     {}\n",
                style::bold("Commands"),
                style::green("build"),
                style::dim("compile Iris program to native targets"),
                style::green("run"),
                style::dim("execute Iris program"),
                style::green("check"),
                style::dim("parse and check a source file"),
                style::green("new"),
                style::dim("create a new Iris project with iris.toml"),
                style::green("lang"),
                style::dim("manage custom language frontends")
            );
            println!(
                "Run '{}' for full details.",
                style::yellow("iris --help")
            );
            Ok(())
        }
    };

    if let Err(err) = res {
        eprintln!("{} {err}", style::bold_red("error:"));
        std::process::exit(1);
    }
}
