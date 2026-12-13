//! What `build.rs` reads from the repository, shared with the tests.
//!
//! Every entry in `templates/` is a kind's folder, and each holds a `_kind.md` with the
//! kind's one-line summary. `base` must exist, and it is always listed first (ADR-0005).
//! Quickening's own `rust-toolchain.toml` sets the Rust release new projects start on
//! (ADR-0006).

use std::fs;
use std::path::{Path, PathBuf};

/// The file in each kind's folder that holds its one-line summary.
pub const KIND_FILE: &str = "_kind.md";

/// The kind every other kind is layered on top of.
pub const BASE: &str = "base";

/// Every file under `dir`, at any depth, sorted.
pub fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    collect(dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|e| format!("Could not read {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("Could not read {}: {e}", dir.display()))?
            .path();
        if path.is_dir() {
            collect(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Every kind in `root`, as (name, summary), with `base` first and the rest sorted.
pub fn kinds(root: &Path) -> Result<Vec<(String, String)>, String> {
    let entries =
        fs::read_dir(root).map_err(|e| format!("Could not read {}: {e}", root.display()))?;
    let mut kinds = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("Could not read {}: {e}", root.display()))?
            .path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("{} is not a UTF-8 name.", path.display()))?
            .to_string();
        if !path.is_dir() {
            return Err(format!(
                "{} is a file, but every entry in {} must be a kind's folder. \
                 Move it into a kind, or remove it.",
                path.display(),
                root.display()
            ));
        }
        let plain = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !plain {
            return Err(format!(
                "{} can't be a kind's folder: a kind's name uses lowercase letters, digits, \
                 and hyphens, starting with a letter, because it is typed after --kind.",
                path.display()
            ));
        }
        let summary_path = path.join(KIND_FILE);
        let summary = fs::read_to_string(&summary_path).map_err(|e| {
            format!(
                "Could not read {}: {e}. Every kind's folder needs a {KIND_FILE} \
                 holding the kind's one-line summary for `quickening kinds`.",
                summary_path.display()
            )
        })?;
        let summary = summary.trim();
        if summary.is_empty() || summary.contains('\n') {
            return Err(format!(
                "{} must hold exactly one non-empty line: the kind's summary for `quickening kinds`.",
                summary_path.display()
            ));
        }
        kinds.push((name, summary.to_string()));
    }
    if !kinds.iter().any(|(name, _)| name == BASE) {
        return Err(format!(
            "{} has no `{BASE}` folder. Every kind is layered on top of `{BASE}`, so it must exist.",
            root.display()
        ));
    }
    kinds.sort_by(|(a, _), (b, _)| (a != BASE, a).cmp(&(b != BASE, b)));
    Ok(kinds)
}

/// The Rust release in a `rust-toolchain.toml`, as (full release, major and minor):
/// `channel = "1.100.1"` gives `("1.100.1", "1.100")`.
pub fn pinned_release(toolchain_toml: &str) -> Result<(String, String), String> {
    let mut channels = toolchain_toml.lines().filter_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "channel").then(|| value.trim())
    });
    let (Some(value), None) = (channels.next(), channels.next()) else {
        return Err("rust-toolchain.toml must set `channel` exactly once.".into());
    };
    let release = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .ok_or_else(|| format!("rust-toolchain.toml's channel {value} must be a quoted string."))?;
    let parts: Vec<&str> = release.split('.').collect();
    let numeric = |part: &&str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    if parts.len() != 3 || !parts.iter().all(numeric) {
        return Err(format!(
            "rust-toolchain.toml's channel is {release:?}, but new projects start on Quickening's \
             pinned release, so it must be a release such as \"1.100.1\", not a channel name."
        ));
    }
    Ok((release.to_string(), format!("{}.{}", parts[0], parts[1])))
}
