mod commands;
mod config;
mod database;
mod directory;
mod peco;
mod repository;

use std::error::Error;
use std::io;
use std::process::ExitCode;

use clap::{ArgAction, CommandFactory, Parser, Subcommand};

use commands::init::Shell;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// bookmark is a tool that allows you to bookmark directories on the CLI command line
///
/// Functions are provided by subcommands.
#[derive(Parser)]
#[command(name = config::APP_NAME, version, disable_version_flag = true)]
struct Cli {
    /// Print version
    #[arg(short = 'v', long, action = ArgAction::Version)]
    version: (),

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Bookmark the current working directory
    Add,
    /// Find bookmarked directories
    Get,
    /// Outputs a script according to the argument shell and makes this application usable
    Init {
        shell: Shell,
        /// Output shell profile settings
        #[arg(short, long)]
        profile: bool,
    },
    /// Removes non-existent directories from the database
    Refresh,
    /// Removes the selected directory from the list of bookmark
    Remove,
    /// Check the database path and other information
    Status,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            // 使い方の誤りも、他のエラーと同じ終了コードにする
            return ExitCode::from(u8::from(e.use_stderr()));
        }
    };

    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // 出力先が先に閉じられただけの場合は、何も表示しない
            if !is_broken_pipe(e.as_ref()) {
                eprintln!("Error: {e}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run(command: Option<Command>) -> Result<()> {
    match command {
        None => Ok(Cli::command().print_help()?),
        Some(Command::Add) => commands::add::run(),
        Some(Command::Get) => commands::get::run(),
        Some(Command::Init { shell, profile }) => commands::init::run(shell, profile),
        Some(Command::Refresh) => commands::refresh::run(),
        Some(Command::Remove) => commands::remove::run(),
        Some(Command::Status) => commands::status::run(),
    }
}

fn is_broken_pipe(e: &(dyn Error + 'static)) -> bool {
    e.downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
}
