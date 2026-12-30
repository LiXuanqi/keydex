mod catalog;
mod config;
mod providers;
#[cfg(any(target_os = "macos", test))]
mod ui;

use catalog::Catalog;
use clap::{Parser, Subcommand};
use providers::Provider;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Parser)]
#[command(version, about)]
#[cfg_attr(
    target_os = "macos",
    command(
        after_help = "With no command, open shortcuts.toml, then catalog.json, or the demo if neither exists."
    )
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Create shortcuts.toml in the Keydex config directory without overwriting it.
    Init,
    #[cfg(target_os = "macos")]
    /// Browse built-in examples without reading your configuration.
    Demo,
    #[cfg(target_os = "macos")]
    /// Open a floating shortcut palette from JSON or manual TOML.
    Show { file: Option<PathBuf> },
    /// Compile TOML sources into a portable JSON catalog.
    Build {
        /// Handwritten shortcuts TOML. May be repeated.
        #[arg(long, value_name = "FILE", required_unless_present = "aerospace")]
        manual: Vec<PathBuf>,
        /// AeroSpace TOML. May be repeated.
        #[arg(long, value_name = "FILE")]
        aerospace: Vec<PathBuf>,
        /// Destination for the catalog.
        #[arg(long, short, value_name = "FILE")]
        output: PathBuf,
    },
}

fn build(manual: Vec<PathBuf>, aerospace: Vec<PathBuf>, output: PathBuf) -> Result<(), String> {
    let mut catalog = Catalog::default();
    let inputs = manual
        .iter()
        .map(|p| (p, Provider::Manual))
        .chain(aerospace.iter().map(|p| (p, Provider::AeroSpace)));
    for (path, provider) in inputs {
        if output.exists() && output.canonicalize().ok() == path.canonicalize().ok() {
            return Err("output must not overwrite an input".into());
        }
        let label = if provider == Provider::Manual || aerospace.len() > 1 {
            path.file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(if provider == Provider::Manual {
                    "manual"
                } else {
                    "aerospace"
                })
        } else {
            "aerospace"
        };
        let bindings = provider
            .read(path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        for binding in bindings {
            catalog.insert(binding, label);
        }
    }
    let data = catalog.finish();
    for (a, b) in data.conflicts() {
        eprintln!(
            "warning: possible conflict on {}: {} / {} ({}) vs {} / {} ({})",
            a.binding.keys[0],
            a.binding.app,
            a.binding.description,
            a.sources.join(", "),
            b.binding.app,
            b.binding.description,
            b.sources.join(", ")
        );
    }
    // Only replace the previous catalog once the complete output is ready.
    let dir = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut file, &data).map_err(|e| e.to_string())?;
    file.write_all(b"\n").map_err(|e| e.to_string())?;
    file.persist(&output)
        .map_err(|e| format!("{}: {e}", output.display()))?;
    Ok(())
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Some(Command::Init) => config::init(),
        Some(Command::Build {
            manual,
            aerospace,
            output,
        }) => build(manual, aerospace, output),
        #[cfg(target_os = "macos")]
        Some(Command::Show { file }) => ui::show(file, false),
        #[cfg(target_os = "macos")]
        Some(Command::Demo) => ui::demo().and_then(ui::open),
        #[cfg(target_os = "macos")]
        None => ui::show(None, true),
        #[cfg(not(target_os = "macos"))]
        None => {
            use clap::CommandFactory;
            Cli::command().print_help().map_err(|e| e.to_string())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
