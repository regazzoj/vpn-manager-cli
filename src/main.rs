use crate::command::{CliCommand, Command};
use clap::Parser;
use log::LevelFilter;

mod command;

#[derive(Parser, Debug)]
#[command(
    version,
    about = r"
     __   _____ _  _   __  __
     \ \ / / _ \ \| | |  \/  |__ _ _ _  __ _ __ _ ___ _ _
      \ V /|  _/ .` | | |\/| / _` | ' \/ _` / _` / -_) '_|
       \_/ |_| |_|\_| |_|  |_\__,_|_||_\__,_\__, \___|_|
                                            |___/
    ",
    long_about = r#"
      __      _______  _   _   __  __
      \ \    / /  __ \| \ | | |  \/  |
       \ \  / /| |__) |  \| | | \  / | __ _ _ __   __ _  __ _  ___ _ __
        \ \/ / |  ___/| . ` | | |\/| |/ _` | '_ \ / _` |/ _` |/ _ \ '__|
         \  /  | |    | |\  | | |  | | (_| | | | | (_| | (_| |  __/ |
          \/   |_|    |_| \_| |_|  |_|\__,_|_| |_|\__,_|\__, |\___|_|
                                                         __/ |
                                                        |___/
    "#,
    author = "JukeBox",
    name = "vpn_manager_cli",
    bin_name = "vpn_manager_cli",
    styles = get_styles()
)]
pub struct VpnManager {
    #[arg(short, long, global = true, action = clap::ArgAction::Count, help = "Add verbosity level to the output (overriden by \"RUST_LOG\" environment variable)")]
    verbose: u8,

    #[arg(short, long, global = true, conflicts_with = "verbose")]
    quiet: bool,

    #[command(subcommand)]
    command: CliCommand,
}

impl VpnManager {
    pub fn run(&self) -> anyhow::Result<()> {
        self.command.execute()
    }
}

fn get_styles() -> clap::builder::Styles {
    clap::builder::Styles::styled()
        .usage(
            anstyle::Style::new()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightBlue))),
        )
        .header(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::Yellow))),
        )
        .literal(
            anstyle::Style::new()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightGreen))),
        )
        .invalid(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightRed))),
        )
        .error(
            anstyle::Style::new()
                .bold()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightRed))),
        )
        .valid(
            anstyle::Style::new()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightGreen))),
        )
        .placeholder(
            anstyle::Style::new()
                .fg_color(Some(anstyle::Color::Ansi(anstyle::AnsiColor::BrightWhite))),
        )
}

fn main() -> anyhow::Result<()> {
    let vpn_manager = VpnManager::parse();

    let level = get_verbosity(&vpn_manager);

    env_logger::Builder::new()
        .filter_level(level)
        .parse_env("RUST_LOG")
        .init();

    if let Err(e) = vpn_manager.run() {
        if vpn_manager.verbose >= 1 {
            eprintln!("{e:?}");
        } else {
            eprintln!("Error: {e}");
        }
        std::process::exit(1);
    }

    Ok(())
}

fn get_verbosity(vpn_manager: &VpnManager) -> LevelFilter {
    if vpn_manager.quiet {
        LevelFilter::Warn
    } else {
        match vpn_manager.verbose {
            0 => LevelFilter::Info,
            1 => LevelFilter::Debug,
            _ => LevelFilter::Trace,
        }
    }
}
