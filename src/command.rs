use clap::Subcommand;
use log::info;
use std::io;
use vpn_manager_core::{VPNProtocol, create_default_configuration_file, edit};
use vpn_manager_core::{
    check_existing_conf_file, check_given_configuration, connect, disconnect, list, toggle,
};

#[derive(Subcommand, Debug, PartialEq)]
pub enum CliCommand {
    /// Connect to the VPN connection according to the given configuration
    Connect {
        #[arg(value_enum)]
        configuration_file: String,
    },
    /// Disconnect from the VPN connection according to the given configuration
    Disconnect {
        #[arg(value_enum)]
        configuration_file: String,
    },
    /// Edit configuration folder
    Edit {
        #[arg(value_enum)]
        folder: String,
        #[arg(short, long, value_parser = clap::value_parser!(VPNProtocol))]
        /// possible value are : openvpn or wireguard
        vpnprotocol: Option<VPNProtocol>,
    },
    /// List all the VPN configuration files found at the configured folders from 'config.toml' file
    List {
        #[arg(short, long, value_parser = clap::value_parser!(VPNProtocol))]
        /// possible value are : openvpn or wireguard
        protocol: Option<VPNProtocol>,
    },
    /// Toggle the VPN connection according to the given configuration
    Toggle {
        #[arg(value_enum)]
        configuration_file: String,
    },
}

pub trait Command {
    fn execute(&self) -> anyhow::Result<()>;
}

impl Command for CliCommand {
    fn execute(&self) -> anyhow::Result<()> {
        match self {
            CliCommand::List { protocol } => {
                check_existing_config(None)?;

                let config_file_list = list(protocol)?;

                if config_file_list.is_empty() {
                    return Err(anyhow::anyhow!("No file config found"));
                }

                config_file_list.iter().for_each(|cf| println!("{}", cf));

                Ok(())
            }

            CliCommand::Connect { configuration_file } => {
                check_existing_config(Some(configuration_file))?;
                connect(configuration_file)
            }

            CliCommand::Disconnect { configuration_file } => {
                check_existing_config(Some(configuration_file))?;
                disconnect(configuration_file)
            }

            CliCommand::Toggle { configuration_file } => {
                check_existing_config(Some(configuration_file))?;
                toggle(configuration_file)
            }
            CliCommand::Edit {
                vpnprotocol,
                folder,
            } => {
                check_existing_config(None)?;
                edit(vpnprotocol, folder)
            }
        }
    }
}

fn check_existing_config(configuration: Option<&str>) -> anyhow::Result<()> {
    let result = match configuration {
        None => check_existing_conf_file(),
        Some(conf_file) => check_given_configuration(conf_file)?,
    };
    if !result {
        if !confirm("Configuration file does not exist\nDo you want to create a default one ?")? {
            info!("Default configuration will be used for given command");
            return Ok(());
        }
        create_default_configuration_file()?
    }

    Ok(())
}

fn confirm(message: &str) -> anyhow::Result<bool> {
    loop {
        println!("{message} [Y/n] (default to 'Y')");
        let mut buffer = String::new();
        io::stdin().read_line(&mut buffer)?;

        match buffer.trim().to_lowercase().as_str() {
            "" | "y" | "yes" | "o" | "oui" => return Ok(true),
            "n" | "no" | "non" => return Ok(false),
            _ => println!("Please answer 'y[es]' or 'n[o]'."),
        }
    }
}
