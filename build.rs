//! Embeds every file under `templates/` into the binary as a static table, lists the kinds
//! from the folders there and the layers each builds from (docs/decisions/templates.md), and records
//! the Rust release Quickening pins, which new Rust projects start on (docs/decisions/rust-kind.md).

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
    // A malformed profile layer stops the build, as a malformed kind does.
    layout::profile_layers(&root, &kinds)?;
    out.push_str("pub static KINDS: &[(&str, &str)] = &[\n");
    for kind in &kinds {
        writeln!(out, "    ({:?}, {:?}),", kind.name, kind.summary)?;
    }
    out.push_str("];\n\npub static KIND_LAYERS: &[(&str, &[&str])] = &[\n");
    for kind in &kinds {
        writeln!(out, "    ({:?}, &{:?}),", kind.name, kind.layers)?;
    }
    out.push_str("];\n\npub static TEMPLATES: &[(&str, &str)] = &[\n");

    for file in layout::files(&root)? {
        let relative = file
            .strip_prefix(&root)?
            .to_str()
            .ok_or_else(|| format!("template path is not UTF-8: {}", file.display()))?
            .replace('\\', "/");
        // A kind's summary and layer list are read above; they are not files to write.
        let in_kind = relative.split_once('/').map(|(_, rest)| rest);
        if in_kind == Some(layout::KIND_FILE) || in_kind == Some(layout::LAYERS_FILE) {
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
