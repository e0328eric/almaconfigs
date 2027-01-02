//! Lenovo Vantage style settings for Legion laptops on Linux.

mod device;
mod elevate;
mod keyboard;
mod monitor;
mod sysfs;
mod tui;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

use device::{Change, Control, Device, Kind};
use sysfs::Sysfs;

/// Lenovo Vantage style settings for Legion laptops on Linux.
///
/// Without a command it opens the interactive screen.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Use a different root instead of `/`. For tests.
    #[arg(long, hide = true, default_value = "/")]
    sysroot: PathBuf,

    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show temperatures, fans, GPU and battery
    Status,
    /// List all settings with their current and allowed values
    List,
    /// Print the value of one setting
    Get { id: String },
    /// Change one or more settings, e.g. `set profile=custom cpu-pl1=90`
    Set {
        #[arg(required = true, value_name = "ID=VALUE", value_parser = parse_pair)]
        changes: Vec<(String, String)>,
    },
    /// Print the current settings as TOML, for use with `apply`
    Export,
    /// Apply the settings in a TOML file
    Apply { file: PathBuf },
}

fn parse_pair(text: &str) -> Result<(String, String), String> {
    match text.split_once('=') {
        Some((id, value)) if !id.is_empty() && !value.is_empty() => {
            Ok((id.to_owned(), value.to_owned()))
        }
        _ => Err("expected ID=VALUE".into()),
    }
}

fn main() -> ExitCode {
    // Exit quietly when the output is piped into something like `head`.
    // SAFETY: restoring the default action installs no handler code.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };

    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let device = Device::new(Sysfs::new(cli.sysroot));
    match cli.command {
        None => tui::run(device)?,
        Some(Cmd::Status) => print!("{}", status(&device)),
        Some(Cmd::List) => print!("{}", list(&device.controls())),
        Some(Cmd::Get { id }) => println!("{}", get(&device, &id)?),
        Some(Cmd::Set { changes }) => return change(&device, &changes),
        Some(Cmd::Export) => print!("{}", export(&device)),
        Some(Cmd::Apply { file }) => return change(&device, &load(&file)?),
    }
    Ok(ExitCode::SUCCESS)
}

fn change(device: &Device, pairs: &[(String, String)]) -> Result<ExitCode> {
    // Validate first, so mistakes show up before any password prompt.
    let changes = device.plan(pairs)?;
    if needs_elevation(device) {
        let status = elevate::set(&changes)?;
        return Ok(if status.success() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    apply_all(device, &changes, |change| {
        println!("{} = {}", change.id, change.value);
    })?;
    Ok(ExitCode::SUCCESS)
}

pub fn needs_elevation(device: &Device) -> bool {
    device.sys.is_real() && !elevate::is_root()
}

/// Stops at the first failure: later changes may depend on earlier ones.
pub fn apply_all(device: &Device, changes: &[Change], mut done: impl FnMut(&Change)) -> Result<()> {
    for change in changes {
        device.apply(change)?;
        done(change);
    }
    Ok(())
}

fn status(device: &Device) -> String {
    let model = monitor::model(&device.sys);
    let snapshot = monitor::snapshot(&device.sys);
    let mut out = format!("{} (BIOS {})\n", model.name, model.bios);
    if let Some(profile) = &snapshot.profile {
        let _ = writeln!(out, "{:<16}{profile}", "Profile");
    }
    for (label, text) in snapshot.lines() {
        let _ = writeln!(out, "{label:<16}{text}");
    }
    out
}

fn list(controls: &[Control]) -> String {
    let mut out = String::new();
    let mut group = "";
    for control in controls {
        if control.group != group {
            if !group.is_empty() {
                out.push('\n');
            }
            group = control.group;
            let _ = writeln!(out, "{group}");
        }
        let value = match &control.value {
            Some(value) => format!("{value}{}", control.unit()),
            None => "?".into(),
        };
        let _ = writeln!(
            out,
            "  {:<16}{value:<13}{:<27}{}",
            control.id,
            control.label,
            control.allowed()
        );
    }
    if controls.iter().any(|c| c.value.is_none()) {
        out.push_str("\n? = reading this needs root\n");
    }
    out
}

fn get(device: &Device, id: &str) -> Result<String> {
    let control = device
        .controls()
        .into_iter()
        .find(|c| c.id == id)
        .with_context(|| format!("unknown or unsupported setting '{id}'"))?;
    control
        .value
        .with_context(|| format!("cannot read '{id}'; try again as root"))
}

fn export(device: &Device) -> String {
    let custom = device.profile().as_deref() == Some("custom");
    let mut out = String::from("# Settings for `lenovo-setting apply`\n");
    for control in device.controls() {
        let Some(value) = &control.value else {
            let _ = writeln!(out, "# {} needs root to read", control.id);
            continue;
        };
        if control.custom_only && !custom {
            continue;
        }
        let _ = match control.kind {
            Kind::Choice(_) => writeln!(out, "{} = \"{value}\"", control.id),
            Kind::Range { .. } => writeln!(out, "{} = {value}", control.id),
        };
    }
    out
}

fn load(file: &Path) -> Result<Vec<(String, String)>> {
    let text =
        fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;
    let table: toml::Table = text
        .parse()
        .with_context(|| format!("{} is not valid TOML", file.display()))?;
    if table.is_empty() {
        bail!("{} contains no settings", file.display());
    }
    table
        .into_iter()
        .map(|(id, value)| {
            let value = match value {
                toml::Value::String(text) => text,
                toml::Value::Integer(number) => number.to_string(),
                _ => bail!("{id}: expected a string or a whole number"),
            };
            Ok((id, value))
        })
        .collect()
}
