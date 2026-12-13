//! Embeds every file under `templates/` into the binary as a static table, lists the kinds
//! from the folders there (ADR-0005), and records the Rust release Quickening pins, which new
//! Rust projects start on (ADR-0006).

#[path = "src/layout.rs"]
mod layout;

use std::env;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("templates");
    println!("cargo::rerun-if-changed=templates");
    println!("cargo::rerun-if-changed=src/layout.rs");
    println!("cargo::rerun-if-changed=rust-toolchain.toml");

    let toolchain = root.with_file_name("rust-toolchain.toml");
    let (release, minor) = layout::pinned_release(&fs::read_to_string(&toolchain)?)?;
    let mut out = format!(
        "pub static RUST_TOOLCHAIN: &str = {release:?};\npub static RUST_VERSION: &str = {minor:?};\n\n"
    );

    let kinds = layout::kinds(&root)?;
    out.push_str("pub static KINDS: &[(&str, &str)] = &[\n");
    for (name, summary) in &kinds {
        writeln!(out, "    ({name:?}, {summary:?}),")?;
    }
    out.push_str("];\n\npub static TEMPLATES: &[(&str, &str)] = &[\n");

    for file in layout::files(&root)? {
        let relative = file
            .strip_prefix(&root)?
            .to_str()
            .ok_or_else(|| format!("template path is not UTF-8: {}", file.display()))?
            .replace('\\', "/");
        // A kind's summary is read above; it is not a file to write into a project.
        if relative.split_once('/').map(|(_, rest)| rest) == Some(layout::KIND_FILE) {
            continue;
        }
        let absolute = file
            .to_str()
            .ok_or_else(|| format!("template path is not UTF-8: {}", file.display()))?;
        writeln!(out, "    ({relative:?}, include_str!({absolute:?})),")?;
    }
    out.push_str("];\n");

    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("templates.rs"),
        out,
    )?;
    Ok(())
}
