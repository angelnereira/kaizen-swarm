use clap::{Parser, Subcommand};
use serde_json::json;

#[derive(Parser, Debug)]
#[command(name = "kaizen", version, about = "Kaizen Swarm CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Print version
    Version,
    /// Print status as JSON
    Status,
    /// Launch the UI (not wired yet)
    Ui {
        /// Port to listen on
        #[arg(long, default_value_t = 4242)]
        port: u16,
        /// Run in read-only mode
        #[arg(long, default_value_t = false)]
        readonly: bool,
        /// Do not open a browser automatically
        #[arg(long = "no-browser", default_value_t = false)]
        no_browser: bool,
    },
}

fn run(command: Command) -> String {
    match command {
        Command::Version => env!("CARGO_PKG_VERSION").to_string(),
        Command::Status => json!({
            "ok": true,
            "version": env!("CARGO_PKG_VERSION")
        })
        .to_string(),
        Command::Ui {
            port,
            readonly,
            no_browser,
        } => {
            let _ = no_browser;
            format!("kaizen ui not wired yet (port={port} readonly={readonly})")
        }
    }
}

fn main() {
    let cli = Cli::parse();
    let out = run(cli.command);
    println!("{out}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_command_returns_package_version() {
        let out = run(Command::Version);
        assert_eq!(out, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn status_command_returns_ok_json() {
        let out = run(Command::Status);
        let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
        assert_eq!(v["ok"], true);
        assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn ui_command_reports_port_and_readonly() {
        let out = run(Command::Ui {
            port: 4242,
            readonly: false,
            no_browser: true,
        });
        assert_eq!(
            out,
            "kaizen ui not wired yet (port=4242 readonly=false)"
        );
    }
}
