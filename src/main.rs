/// Core src of oxu

/// Including libraries
use anyhow::{Context, Result, bail};
use std::io::{IsTerminal, Read};
use std::path::PathBuf;

fn read_stdin_safe(n: usize) -> Result<PathBuf> {
    if std::io::stdin().is_terminal() {
        bail!("No empty reading from terminal");
    }
    let mut files = Vec::new();
    std::io::stdin()
        .lock()
        .read_to_end(&mut files)
        .context("reading stdin")?;
    
}
