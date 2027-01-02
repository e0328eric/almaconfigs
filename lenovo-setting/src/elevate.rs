//! Re-runs this program as root for the few operations that need it.

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitStatus};

use anyhow::{Context, Result};

use crate::device::Change;

const HELPERS: &[&str] = &["doas", "sudo", "pkexec"];

pub fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and cannot fail.
    unsafe { libc::geteuid() == 0 }
}

/// Runs `set` with the given changes through doas, sudo or pkexec.
pub fn set(changes: &[Change]) -> Result<ExitStatus> {
    let helper = HELPERS
        .iter()
        .find_map(|name| find_in_path(name))
        .context("this needs root, and none of doas, sudo or pkexec is installed")?;
    let exe = env::current_exe().context("cannot locate this program")?;
    Command::new(&helper)
        .arg(exe)
        .arg("set")
        .args(changes.iter().map(|c| format!("{}={}", c.id, c.value)))
        .status()
        .with_context(|| format!("cannot run {}", helper.display()))
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}
