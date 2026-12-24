mod build_cmd;
mod cli;
mod lang;
mod run_cmd;
mod style;

use argh::FromArgs;
use build_cmd::execute_build;
use cli::{Command, IrisCli};
use lang::execute_lang;
use run_cmd::execute_run;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && (args[1] == "--version" || args[1] == "-V") {
        println!("{} {}", style::bold_cyan("iris"), env!("CARGO_PKG_VERSION"));
        return;
    }

    let cmd_name = args.first().map(|s| s.as_str()).unwrap_or("iris");

    let normalized_args: Vec<String> = args
        .iter()
        .skip(1)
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
        Some(Command::Build(build)) => execute_build(build),
        Some(Command::Run(run)) => execute_run(run),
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
                "{}:\n  {}    {}\n  {}      {}\n  {}     {}\n",
                style::bold("Commands"),
                style::green("build"),
                style::dim("compile Iris program to native targets"),
                style::green("run"),
                style::dim("execute Iris program"),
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
