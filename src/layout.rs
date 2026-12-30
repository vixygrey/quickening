//! What `build.rs` reads from the repository, shared with the tests.
//!
//! Every entry in `templates/` is a kind's folder, and each holds a `_kind.md` with the
//! kind's one-line summary. `base` must exist, and it is always listed first (docs/decisions/templates.md).
//! `templates/_layers/` holds shared layers, never offered as kinds; a kind names the ones
//! it builds on, in order, in `_layers.md` (docs/decisions/templates.md).
//! `templates/_profiles/` holds the layers `--audited` adds after the kind: `audited`, then
//! `audited-<kind>` where one exists (docs/decisions/audited-projects.md).
//! Quickening's own `rust-toolchain.toml` sets the Rust release new projects start on
//! (docs/decisions/rust-kind.md).

use std::fs;
use std::path::{Path, PathBuf};

/// The file in each kind's folder that holds its one-line summary.
pub const KIND_FILE: &str = "_kind.md";

/// The file in a kind's folder naming the shared layers it builds on, in order.
pub const LAYERS_FILE: &str = "_layers.md";

/// The folder in `templates/` that holds shared layers.
pub const LAYERS_DIR: &str = "_layers";

/// The folder in `templates/` that holds the profile layers `--audited` adds.
pub const PROFILES_DIR: &str = "_profiles";

/// The one profile, and the prefix of its kind-specific layers, `audited-<kind>`.
pub const AUDITED: &str = "audited";

/// The kind every other kind is layered on top of.
pub const BASE: &str = "base";

/// A kind: its name, its one-line summary, and the template folders a project of this kind
/// is built from, in order, such as `["base", "_layers/node", "typescript"]`.
#[derive(Debug, PartialEq)]
pub struct Kind {
    pub name: String,
    pub summary: String,
    pub layers: Vec<String>,
}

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

/// Whether `name` can name a kind or a shared layer: lowercase letters, digits, and hyphens,
/// starting with a letter.
fn plain_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The shared layers in `root/_layers/`, which may be absent.
fn shared_layers(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join(LAYERS_DIR);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries =
        fs::read_dir(&dir).map_err(|e| format!("Could not read {}: {e}", dir.display()))?;
    let mut layers = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("Could not read {}: {e}", dir.display()))?
            .path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("{} is not a UTF-8 name.", path.display()))?
            .to_string();
        if !path.is_dir() || !plain_name(&name) {
            return Err(format!(
                "{} can't be a shared layer: every entry in {} must be a folder named with \
                 lowercase letters, digits, and hyphens, starting with a letter.",
                path.display(),
                dir.display()
            ));
        }
        for reserved in [KIND_FILE, LAYERS_FILE] {
            if path.join(reserved).exists() {
                return Err(format!(
                    "{} has a {reserved}, but a shared layer is not a kind and builds on no \
                     other layer. Remove it.",
                    path.display()
                ));
            }
        }
        layers.push(name);
    }
    Ok(layers)
}

/// The shared layers a kind's `_layers.md` names, checked against those that exist.
fn layers_of(kind_dir: &Path, available: &[String]) -> Result<Vec<String>, String> {
    let path = kind_dir.join(LAYERS_FILE);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text =
        fs::read_to_string(&path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let text = text.trim();
    if text.is_empty() || text.contains('\n') {
        return Err(format!(
            "{} must hold exactly one line: the shared layers this kind builds on, in order, \
             separated by spaces, such as `node`.",
            path.display()
        ));
    }
    let mut layers: Vec<String> = Vec::new();
    for name in text.split_whitespace() {
        if !available.iter().any(|layer| layer == name) {
            return Err(format!(
                "{} names the shared layer `{name}`, but there is no {LAYERS_DIR}/{name}/ folder. \
                 Add it, or remove the name.",
                path.display()
            ));
        }
        if layers.iter().any(|layer| layer == name) {
            return Err(format!("{} names `{name}` twice.", path.display()));
        }
        layers.push(name.to_string());
    }
    Ok(layers)
}

/// Every kind in `root`, with `base` first and the rest sorted.
pub fn kinds(root: &Path) -> Result<Vec<Kind>, String> {
    let available = shared_layers(root)?;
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
        if (name == LAYERS_DIR || name == PROFILES_DIR) && path.is_dir() {
            continue;
        }
        if !path.is_dir() {
            return Err(format!(
                "{} is a file, but every entry in {} must be a kind's folder. \
                 Move it into a kind, or remove it.",
                path.display(),
                root.display()
            ));
        }
        if !plain_name(&name) {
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
        let shared = layers_of(&path, &available)?;
        if name == BASE && !shared.is_empty() {
            return Err(format!(
                "{} names shared layers, but `{BASE}` is the first layer of every kind and \
                 builds on nothing. Remove it.",
                path.join(LAYERS_FILE).display()
            ));
        }
        let mut layers = vec![BASE.to_string()];
        layers.extend(
            shared
                .into_iter()
                .map(|layer| format!("{LAYERS_DIR}/{layer}")),
        );
        if name != BASE {
            layers.push(name.clone());
        }
        kinds.push(Kind {
            name,
            summary: summary.to_string(),
            layers,
        });
    }
    if !kinds.iter().any(|kind| kind.name == BASE) {
        return Err(format!(
            "{} has no `{BASE}` folder. Every kind is layered on top of `{BASE}`, so it must exist.",
            root.display()
        ));
    }
    kinds.sort_by(|a, b| (a.name != BASE, &a.name).cmp(&(b.name != BASE, &b.name)));
    Ok(kinds)
}

/// The profile layers in `root/_profiles/`, which may be absent: `audited`, and
/// `audited-<kind>` for any of `kinds`, each a folder that is neither a kind nor builds on
/// other layers (docs/decisions/templates.md).
pub fn profile_layers(root: &Path, kinds: &[Kind]) -> Result<Vec<String>, String> {
    let dir = root.join(PROFILES_DIR);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries =
        fs::read_dir(&dir).map_err(|e| format!("Could not read {}: {e}", dir.display()))?;
    let mut layers = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("Could not read {}: {e}", dir.display()))?
            .path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("{} is not a UTF-8 name.", path.display()))?
            .to_string();
        let for_a_kind = name
            .strip_prefix(AUDITED)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|kind| kinds.iter().any(|k| k.name == kind));
        if !path.is_dir() || (name != AUDITED && !for_a_kind) {
            return Err(format!(
                "{} can't be a profile layer: every entry in {} must be a folder named \
                 `{AUDITED}`, or `{AUDITED}-<kind>` for a kind in templates/.",
                path.display(),
                dir.display()
            ));
        }
        for reserved in [KIND_FILE, LAYERS_FILE] {
            if path.join(reserved).exists() {
                return Err(format!(
                    "{} has a {reserved}, but a profile layer is not a kind and builds on no \
                     other layer. Remove it.",
                    path.display()
                ));
            }
        }
        layers.push(format!("{PROFILES_DIR}/{name}"));
    }
    layers.sort();
    Ok(layers)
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
