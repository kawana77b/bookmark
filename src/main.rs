mod cmd;
mod config;
mod database;
mod model;
mod path;
mod picker;
mod repository;

use std::error::Error;
use std::io;
use std::process::ExitCode;

use clap::{ArgAction, CommandFactory, Parser, Subcommand};

use cmd::init::Shell;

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
    /// Outputs a completion script for the argument shell
    Completion { shell: Shell },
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
            // Use the same exit code for usage errors as for other errors
            return ExitCode::from(u8::from(e.use_stderr()));
        }
    };

    match run(cli.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // Stay silent if the reader merely closed the output early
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
        Some(Command::Add) => cmd::add::run(),
        Some(Command::Completion { shell }) => cmd::completion::run(shell, Cli::command()),
        Some(Command::Get) => cmd::get::run(),
        Some(Command::Init { shell, profile }) => cmd::init::run(shell, profile),
        Some(Command::Refresh) => cmd::refresh::run(),
        Some(Command::Remove) => cmd::remove::run(),
        Some(Command::Status) => cmd::status::run(),
    }
}

fn is_broken_pipe(e: &(dyn Error + 'static)) -> bool {
    e.downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
}
