use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn main() -> Result<(), String> {
    const HELP_SOURCE: &str = "docs/HELP.md";
    println!("cargo:rerun-if-changed={HELP_SOURCE}");

    let mut pandoc = Command::new("pandoc")
        .args(["-s", "-f", "markdown", "-t", "man", HELP_SOURCE])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("Cannot start pandoc (required to build rtyping): {error}"))?;
    let man_page = pandoc.stdout.take().ok_or("Cannot read pandoc stdout")?;
    let rendered = Command::new("groff")
        .args(["-Tutf8", "-man", "-rLL=64n", "-rLT=64n", "-rHY=0", "-dAD=l"])
        .env_remove("GROFF_NO_SGR")
        .stdin(man_page)
        .output();
    let pandoc_status = pandoc.wait();

    let rendered = rendered
        .map_err(|error| format!("Cannot run GNU groff (required to build rtyping): {error}"))?;
    let pandoc_status =
        pandoc_status.map_err(|error| format!("Cannot wait for pandoc: {error}"))?;
    if !rendered.status.success() {
        return Err(format!(
            "groff failed ({}): {}",
            rendered.status,
            String::from_utf8_lossy(&rendered.stderr).trim()
        ));
    }
    if !pandoc_status.success() {
        return Err(format!(
            "pandoc failed ({pandoc_status}). See stderr above."
        ));
    }

    let out_dir = env::var_os("OUT_DIR").ok_or("Cargo did not set OUT_DIR")?;
    fs::write(PathBuf::from(out_dir).join("help.txt"), rendered.stdout)
        .map_err(|error| format!("Cannot write help.txt to OUT_DIR: {error}"))
}
