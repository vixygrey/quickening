//! Embeds every file under `templates/` into the binary as a static table.

use std::env;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("templates");
    println!("cargo::rerun-if-changed=templates");

    let mut files = Vec::new();
    collect(&root, &mut files)?;
    files.sort();

    let mut table = String::from("pub static TEMPLATES: &[(&str, &str)] = &[\n");
    for file in &files {
        let relative = file
            .strip_prefix(&root)?
            .to_str()
            .ok_or_else(|| format!("template path is not UTF-8: {}", file.display()))?
            .replace('\\', "/");
        let absolute = file
            .to_str()
            .ok_or_else(|| format!("template path is not UTF-8: {}", file.display()))?;
        writeln!(table, "    ({relative:?}, include_str!({absolute:?})),")?;
    }
    table.push_str("];\n");

    fs::write(
        PathBuf::from(env::var("OUT_DIR")?).join("templates.rs"),
        table,
    )?;
    Ok(())
}
