//! Quickening scaffolds new projects for the estate.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[cfg(test)]
mod layout;

// `RUST_TOOLCHAIN` and `RUST_VERSION`: the Rust release Quickening pins, such as `1.100.1`,
// and its major and minor, such as `1.100`; a new Rust project starts on them (docs/decisions/rust-kind.md).
// `KINDS`: every kind, from the folders in `templates/`, as (name, summary), `base` first.
// `KIND_LAYERS`: each kind's template folders in the order they are layered, such as
// `["base", "_layers/node", "typescript"]` (docs/decisions/templates.md).
// `TEMPLATES`: every template file, as (path under `templates/`, contents).
include!(concat!(env!("OUT_DIR"), "/templates.rs"));

/// The folder in `templates/` holding the profile layers, and the one profile
/// (docs/decisions/audited-projects.md); `src/layout.rs` checks the folder's layout as it builds.
const PROFILES_DIR: &str = "_profiles";
const AUDITED: &str = "audited";

/// The documents `--audited` drafts for a person to finish, as `hedgewitch tend --adopt
/// audited` drafts them (docs/decisions/audited-projects.md).
const AUDITED_DRAFTS: [&str; 4] = [
    "docs/decisions/audited.md",
    "docs/data-inventory.md",
    "docs/threat-model.md",
    "AI-DECLARATION.md",
];

const DEFAULT_OWNER: &str = "vixygrey";
const UNDECIDED: &str = "_to be decided_";

const USAGE: &str = "\
Scaffold a new project with AGENTS.md, a brand guide, decision records,
issue and pull request templates, and editor and git configuration.

Usage:
  quickening new <name> [options]
  quickening kinds
  quickening --help | --version

Options for `new`:
  --kind <kind>          {kinds}
                         (default: base; `quickening kinds` describes each)
  --display-name <text>  The name as written in prose, for example \"VixenTec\"
                         (default: <name> with its first letter capitalized)
  --glyph <glyph>        The project's glyph, for example 🌿
  --room <room>          The project's room: its place in the estate, the shared
                         theme across the owner's repositories, for example
                         \"the grounds\"
  --hook <text>          A short line under the name
  --description <text>   One or two sentences on what the project is
  --owner <owner>        GitHub owner for links (default: vixygrey)
  --repo <repo>          GitHub repository name for links, when it differs
                         from the project name (default: <name>)
  --into <dir>           Where to create the project (default: ./<name>)
  --no-vcs               Don't create a repository (alias: --no-git). Otherwise
                         the project is a git repository
  --audited              Start under Muniment's audited profile, with its
                         documents drafted for you to finish
";

#[derive(Debug)]
enum Error {
    Usage(String),
    /// Whatever was reading the output stopped reading, such as `head` or a closed pager.
    OutputClosed,
    Output(io::Error),
    NotEmpty(PathBuf),
    Io {
        path: PathBuf,
        source: io::Error,
    },
    RepoInit {
        path: PathBuf,
        detail: String,
    },
    Unfilled {
        file: String,
        marker: String,
    },
    Lockfile {
        path: PathBuf,
        detail: String,
        repo_pending: bool,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::OutputClosed => write!(
                f,
                "Whatever was reading Quickening's output stopped before it was all printed."
            ),
            Error::Output(source) => write!(
                f,
                "Could not print to standard output: {source}.\n\
                 Check where the output is going, then run the command again."
            ),
            Error::Usage(message) => {
                write!(f, "{message}\nRun `quickening --help` to see the usage.")
            }
            Error::NotEmpty(path) => write!(
                f,
                "{} already exists and is not empty, so nothing was written.\n\
                 Choose another name, or pass --into with an empty or new directory.",
                path.display()
            ),
            Error::Io { path, source } => write!(
                f,
                "Could not write {}: {source}.\n\
                 Check that the directory is writable, then run the command again.",
                path.display()
            ),
            Error::RepoInit { path, detail } => write!(
                f,
                "The files were written to {}, but `{INIT_COMMAND}` failed: {detail}\n\
                 Run `{INIT_COMMAND}` there yourself, or pass --no-vcs next time.",
                path.display()
            ),
            Error::Unfilled { file, marker } => write!(
                f,
                "Template {file} contains {marker}, which nothing fills, so nothing was written.\n\
                 This is a bug in Quickening's templates; please report it. \
                 (A template writes `{{{{{{{{` for a literal `{{{{`.)"
            ),
            Error::Lockfile {
                path,
                detail,
                repo_pending,
            } => {
                write!(
                    f,
                    "The files were written to {}, but `cargo generate-lockfile --offline` failed: {detail}\n\
                     If Rust {RUST_TOOLCHAIN} isn't installed, install it with \
                     `rustup toolchain install {RUST_TOOLCHAIN}`. Then run \
                     `cargo generate-lockfile --offline` there",
                    path.display()
                )?;
                if *repo_pending {
                    write!(f, ", followed by `{INIT_COMMAND}`")?;
                }
                write!(f, ".")
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum Cli {
    Help,
    Version,
    Kinds,
    New(Box<Options>),
}

#[derive(Debug, PartialEq)]
struct Options {
    name: String,
    kind: String,
    display_name: Option<String>,
    glyph: Option<String>,
    room: Option<String>,
    hook: Option<String>,
    description: Option<String>,
    owner: String,
    repo: Option<String>,
    into: Option<PathBuf>,
    vcs: bool,
    /// Whether the project starts under Muniment's audited profile (docs/decisions/audited-projects.md).
    audited: bool,
}

fn parse(args: &[String]) -> Result<Cli, Error> {
    let Some(first) = args.first() else {
        return Ok(Cli::Help);
    };
    match first.as_str() {
        "-h" | "--help" | "help" => return Ok(Cli::Help),
        "-V" | "--version" => return Ok(Cli::Version),
        "kinds" => {
            return match &args[1..] {
                [] => Ok(Cli::Kinds),
                [flag] if flag == "-h" || flag == "--help" => Ok(Cli::Help),
                [extra, ..] => Err(Error::Usage(format!(
                    "`kinds` takes no arguments, but got `{extra}`."
                ))),
            };
        }
        "new" => {}
        other => return Err(Error::Usage(format!("Unknown command `{other}`."))),
    }

    let mut name = None;
    let mut options = Options {
        name: String::new(),
        kind: "base".into(),
        display_name: None,
        glyph: None,
        room: None,
        hook: None,
        description: None,
        owner: DEFAULT_OWNER.into(),
        repo: None,
        into: None,
        vcs: true,
        audited: false,
    };

    let mut rest = args[1..].iter();
    while let Some(arg) = rest.next() {
        let mut value = |flag: &str| {
            rest.next()
                .cloned()
                .ok_or_else(|| Error::Usage(format!("{flag} needs a value.")))
        };
        match arg.as_str() {
            "-h" | "--help" => return Ok(Cli::Help),
            "--kind" => options.kind = value("--kind")?,
            "--display-name" => options.display_name = Some(value("--display-name")?),
            "--glyph" => options.glyph = Some(value("--glyph")?),
            "--room" => options.room = Some(value("--room")?),
            "--hook" => options.hook = Some(value("--hook")?),
            "--description" => options.description = Some(value("--description")?),
            "--owner" => options.owner = value("--owner")?,
            "--repo" => options.repo = Some(value("--repo")?),
            "--into" => options.into = Some(PathBuf::from(value("--into")?)),
            "--no-vcs" | "--no-git" => options.vcs = false,
            "--audited" => options.audited = true,
            flag if flag.starts_with('-') => {
                return Err(Error::Usage(format!("Unknown option `{flag}`.")));
            }
            positional => {
                if name.replace(positional.to_string()).is_some() {
                    return Err(Error::Usage(format!(
                        "Unexpected extra argument `{positional}`; `new` takes one name."
                    )));
                }
            }
        }
    }

    options.name = name.ok_or_else(|| Error::Usage("`new` needs a project name.".into()))?;
    validate(&options)?;
    Ok(Cli::New(Box::new(options)))
}

fn validate(options: &Options) -> Result<(), Error> {
    let name = &options.name;
    let plain = name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    let starts_with_letter = name.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    if !plain || !starts_with_letter || name.ends_with('-') || name.contains("--") {
        return Err(Error::Usage(format!(
            "`{name}` can't be used as a project name. Use lowercase letters, digits, \
             and single hyphens, starting with a letter, because it becomes the package name."
        )));
    }

    if !KINDS.iter().any(|(kind, _)| *kind == options.kind) {
        let known: Vec<&str> = KINDS.iter().map(|(kind, _)| *kind).collect();
        return Err(Error::Usage(format!(
            "Unknown kind `{}`. Choose one of: {}.",
            options.kind,
            known.join(", ")
        )));
    }

    let owner_ok = !options.owner.is_empty()
        && options
            .owner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !owner_ok {
        return Err(Error::Usage(format!(
            "`{}` isn't a valid GitHub owner. Use letters, digits, and hyphens.",
            options.owner
        )));
    }

    if let Some(repo) = &options.repo {
        let repo_ok = (1..=100).contains(&repo.len())
            && repo != "."
            && repo != ".."
            && repo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if !repo_ok {
            return Err(Error::Usage(format!(
                "`{repo}` isn't a valid GitHub repository name. \
                 Use up to 100 letters, digits, hyphens, underscores, and dots."
            )));
        }
    }

    let texts = [
        ("--display-name", &options.display_name),
        ("--glyph", &options.glyph),
        ("--room", &options.room),
        ("--hook", &options.hook),
        ("--description", &options.description),
    ];
    for (flag, text) in texts {
        if let Some(text) = text {
            if text.trim().is_empty() {
                return Err(Error::Usage(format!("{flag} can't be empty.")));
            }
            if text.contains(['\n', '\r', '|']) || text.contains("{{") {
                return Err(Error::Usage(format!(
                    "{flag} can't contain line breaks, `|`, or `{{{{`, \
                     because the value is placed in Markdown tables and templates."
                )));
            }
        }
    }
    Ok(())
}

/// Turns a template path into an output path: `dot-` at the start of a component becomes `.`.
fn output_path(template: &str) -> String {
    template
        .split('/')
        .map(|part| match part.strip_prefix("dot-") {
            Some(rest) => format!(".{rest}"),
            None => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Renders every file for a kind: `base` first, then the shared layers the kind names, then
/// the kind's own layer on top (docs/decisions/templates.md). An audited project adds the
/// `audited` profile layer, then `audited-<kind>` where it exists (docs/decisions/audited-projects.md).
///
/// Within a layer, `_fragments/<key>.md` fills `{{fragment:<key>}}`, a file ending in
/// `.append` is added to the end of the same file from an earlier layer, and any other
/// file is written as is (replacing an earlier layer's file of the same path).
/// Markers are then filled by [`fill`].
fn render(
    kind: &str,
    audited: bool,
    vars: &BTreeMap<&str, String>,
) -> Result<BTreeMap<String, String>, Error> {
    let mut layers: Vec<String> = KIND_LAYERS
        .iter()
        .find(|(name, _)| *name == kind)
        .map_or(&[][..], |(_, layers)| *layers)
        .iter()
        .map(|layer| (*layer).to_string())
        .collect();
    if audited {
        // A profile layer that doesn't exist has no files, so it adds nothing.
        layers.push(format!("{PROFILES_DIR}/{AUDITED}"));
        layers.push(format!("{PROFILES_DIR}/{AUDITED}-{kind}"));
    }

    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut fragments: BTreeMap<String, String> = BTreeMap::new();

    for layer in layers {
        let prefix = format!("{layer}/");
        let mut appends = Vec::new();
        for (path, content) in TEMPLATES {
            let Some(relative) = path.strip_prefix(&prefix) else {
                continue;
            };
            if let Some(fragment) = relative.strip_prefix("_fragments/") {
                let key = fragment.trim_end_matches(".md").to_string();
                fragments.insert(key, content.trim_end().to_string());
            } else if let Some(target) = relative.strip_suffix(".append") {
                appends.push((output_path(target), *content));
            } else {
                files.insert(output_path(relative), (*content).to_string());
            }
        }
        for (target, content) in appends {
            append(files.entry(target).or_default(), content);
        }
    }

    files
        .into_iter()
        .map(|(path, content)| match fill(&content, &fragments, vars) {
            Ok(filled) => Ok((path, filled)),
            Err(marker) => Err(Error::Unfilled { file: path, marker }),
        })
        .collect()
}

/// Adds `addition` to the end of `file`, separated by exactly one blank line however many
/// newlines `file` ends with. An empty `file` gets `addition` alone.
fn append(file: &mut String, addition: &str) {
    if !file.is_empty() {
        file.truncate(file.trim_end_matches('\n').len());
        file.push_str("\n\n");
    }
    file.push_str(addition);
}

/// Fills a template's markers in one pass from left to right.
///
/// `{{{{` is a literal `{{`. `{{fragment:<key>}}` is replaced by that fragment, filled the
/// same way except that a fragment can't contain another fragment. `{{<key>}}` is replaced
/// by that variable. Filled text is never scanned again, so a value can't form a marker.
/// A fragment that is empty and stands alone on its line removes the line, so a kind can
/// leave out a line another kind fills.
/// Any other `{{`, including one with no closing `}}`, is returned as the error.
fn fill(
    content: &str,
    fragments: &BTreeMap<String, String>,
    vars: &BTreeMap<&str, String>,
) -> Result<String, String> {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        if let Some(after) = rest.strip_prefix("{{{{") {
            out.push_str("{{");
            rest = after;
            continue;
        }
        let Some(end) = rest.find("}}") else {
            return Err(rest.lines().next().unwrap_or(rest).to_string());
        };
        let marker = &rest[..end + 2];
        let key = &rest[2..end];
        if let Some(fragment) = key
            .strip_prefix("fragment:")
            .and_then(|name| fragments.get(name))
        {
            let filled = fill(fragment, &BTreeMap::new(), vars)?;
            let after = &rest[end + 2..];
            if filled.is_empty()
                && (out.is_empty() || out.ends_with('\n'))
                && let Some(next) = after.strip_prefix('\n')
            {
                rest = next;
                continue;
            }
            out.push_str(&filled);
        } else if let Some(value) = vars.get(key) {
            out.push_str(value);
        } else {
            return Err(marker.to_string());
        }
        rest = &rest[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The name as written in prose: the project name with its first letter capitalized.
fn derived_display_name(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_ascii_uppercase().to_string() + chars.as_str())
        .unwrap_or_default()
}

/// `text` with the characters HTML treats specially written as entities, so it can be placed
/// in element content or a quoted attribute. `{` and `}` are written as entities too, because
/// Svelte and Astro templates read them as the start and end of an expression.
fn escape_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '{' => out.push_str("&#123;"),
            '}' => out.push_str("&#125;"),
            other => out.push(other),
        }
    }
    out
}

/// The template variables for `options`.
fn variables(options: &Options) -> BTreeMap<&'static str, String> {
    let undecided = |value: &Option<String>| value.clone().unwrap_or_else(|| UNDECIDED.to_string());
    let display_name = options
        .display_name
        .clone()
        .unwrap_or_else(|| derived_display_name(&options.name));

    let mut vars = BTreeMap::new();
    vars.insert("name", options.name.clone());
    vars.insert("owner", options.owner.clone());
    vars.insert(
        "repo",
        options.repo.clone().unwrap_or_else(|| options.name.clone()),
    );
    vars.insert("glyph", undecided(&options.glyph));
    // A room is written in italics, but the placeholder already is, so it isn't wrapped again.
    vars.insert(
        "room",
        options
            .room
            .as_ref()
            .map_or_else(|| UNDECIDED.to_string(), |room| format!("_{room}_")),
    );
    vars.insert("hook", undecided(&options.hook));
    // The README's title and hook are left out, not marked "to be decided", when not given.
    vars.insert(
        "readme_title",
        match &options.glyph {
            Some(glyph) => format!("{glyph} {display_name}"),
            None => display_name.clone(),
        },
    );
    vars.insert(
        "readme_hook",
        match &options.hook {
            Some(hook) => format!("**{hook}**"),
            None => "<!-- The hook, a short gothic line, goes here once it is decided \
                     (see .assets/BRAND.md). -->"
                .to_string(),
        },
    );
    vars.insert(
        "description",
        options.description.clone().unwrap_or_else(|| {
            format!("{display_name} has not been described yet. Replace this line with one or two sentences on what it is.")
        }),
    );
    vars.insert("display_name_html", escape_html(&display_name));
    vars.insert("display_name", display_name);

    if options.kind == "rust" {
        vars.insert("rust_toolchain", RUST_TOOLCHAIN.to_string());
        vars.insert("rust_version", RUST_VERSION.to_string());
    }
    vars
}

fn write_files(root: &Path, files: &BTreeMap<String, String>) -> Result<(), Error> {
    let io_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| Error::Io { path, source }
    };
    match fs::read_dir(root) {
        Ok(mut entries) => {
            if entries.next().is_some() {
                return Err(Error::NotEmpty(root.to_path_buf()));
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(io_error(root)(e)),
    }
    for (relative, content) in files {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io_error(parent))?;
        }
        fs::write(&path, content).map_err(io_error(&path))?;
    }
    Ok(())
}

/// How to create the repository by hand, for errors that leave it to the user.
const INIT_COMMAND: &str = "git init -b main";

/// Creates the project's git repository, on `main` (Muniment's version-control.md).
///
/// `git` is the program to run as git, so tests can stand in for it.
fn init_repository(root: &Path, git: &str) -> Result<(), Error> {
    let failure = |detail: String| Error::RepoInit {
        path: root.to_path_buf(),
        detail,
    };
    match Command::new(git)
        .args(["init", "--quiet", "--initial-branch=main"])
        .current_dir(root)
        .output()
    {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(failure(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        )),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(failure(
            "git isn't installed or isn't on PATH. Install it from https://git-scm.com.".into(),
        )),
        Err(e) => Err(failure(e.to_string())),
    }
}

/// Writes `Cargo.lock` for a new Rust project, so its `--locked` checks pass (docs/decisions/rust-kind.md).
///
/// `--offline` keeps Cargo from reaching the network, and `RUSTUP_AUTO_INSTALL=0` keeps
/// rustup from downloading the pinned release; if it isn't installed, this fails instead.
fn generate_lockfile(root: &Path, repo_pending: bool) -> Result<(), Error> {
    let failure = |detail: String| Error::Lockfile {
        path: root.to_path_buf(),
        detail,
        repo_pending,
    };
    let output = match Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .env("RUSTUP_AUTO_INSTALL", "0")
        .current_dir(root)
        .output()
    {
        Ok(output) => output,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(failure(
                "`cargo` isn't installed or isn't on PATH. Install Rust with rustup (https://rustup.rs).".into(),
            ));
        }
        Err(e) => return Err(failure(e.to_string())),
    };
    if output.status.success() {
        Ok(())
    } else {
        Err(failure(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ))
    }
}

/// The steps left to the user after `quickening new`, in the order to take them.
fn next_steps(options: &Options) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    let on_node = KIND_LAYERS
        .iter()
        .any(|(kind, layers)| *kind == options.kind && layers.contains(&"_layers/node"));
    if on_node {
        notes.push(
            "Run `mise trust && mise install` for Node and pnpm, then `pnpm install`, \
             which installs the tools and writes pnpm-lock.yaml; commit that file."
                .into(),
        );
    }
    if options.audited {
        notes.push(format!(
            "Finish the audited profile's drafts, replacing every \"(to be written\" in {}: \
             `hedgewitch tend`, and so CI, fails until they are done. Accept \
             docs/decisions/audited.md last, which turns the profile on.",
            AUDITED_DRAFTS.join(", ")
        ));
        notes.push(if options.kind == "rust" {
            "Once the profile is on, each release owes Muniment's release evidence, which \
             .github/workflows/release.yml builds and uploads when you push a signed tag."
                .into()
        } else {
            "Once the profile is on, each release owes Muniment's release evidence; Quickening \
             writes no release workflow for this kind, so the project's own must upload it."
                .into()
        });
    }
    if [&options.glyph, &options.room, &options.hook]
        .iter()
        .any(|v| v.is_none())
    {
        notes.push(
            "Fill in the parts marked \"to be decided\" in .assets/BRAND.md, \
             and add the glyph and hook to README.md's title."
                .into(),
        );
    }
    if options.description.is_none() {
        notes.push(
            "Describe the project in AGENTS.md under \"What this project is\", \
             and in README.md under its title."
                .into(),
        );
    }
    let owner = &options.owner;
    let repo = options.repo.as_deref().unwrap_or(&options.name);
    notes.push(format!(
        "Create the repository on GitHub, which adds it as the `origin` remote: \
         `gh repo create {owner}/{repo} --private --source .` (or `--public`)."
    ));
    notes.push(
        "Install the hooks that scan for secrets, once in each clone, with \
         `pre-commit install --hook-type pre-commit --hook-type pre-push`. Then commit the \
         files and push `main` with `git push -u origin main`."
            .into(),
    );
    notes.push(format!(
        "Turn on private vulnerability reporting, which the issue forms' security link \
         needs: `gh api -X PUT repos/{owner}/{repo}/private-vulnerability-reporting`."
    ));
    notes.push(format!(
        "Let pull requests land only as merge commits, which keep their commits' signatures \
         (Muniment's landing.md): `gh api -X PATCH repos/{owner}/{repo} \
         -F allow_merge_commit=true -F allow_squash_merge=false -F allow_rebase_merge=false`."
    ));
    // Every kind writes a CI workflow, which at least runs hedgewitch tend (Muniment's ci.md).
    notes.push(
        "Protect `main` with a ruleset (Settings, then Rules) that requires pull requests, \
         signed commits, and the CI workflow's `Checks` job on a branch that is up to date \
         with `main` (GitHub offers a check only after it has run once), with no bypass \
         actors. Leave linear history off, because it refuses merge commits."
            .into(),
    );
    notes
}

/// Writes `text` to `out` and flushes it. A reader that has stopped reading, such as `head`,
/// is `Error::OutputClosed`, which `main` treats as a clean exit; any other failure is an
/// error to report.
fn write_output(out: &mut impl Write, text: &str) -> Result<(), Error> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|e| match e.kind() {
            io::ErrorKind::BrokenPipe => Error::OutputClosed,
            _ => Error::Output(e),
        })
}

/// What `quickening new` prints once the project is written: the files, the repository,
/// and the next steps.
fn creation_report(options: &Options, root: &Path, written: &[&str], notes: &[String]) -> String {
    let mut out = format!(
        "Created {} ({}{}) in {}, {} files.\n",
        options.name,
        options.kind,
        if options.audited { ", audited" } else { "" },
        root.display(),
        written.len()
    );
    for file in written {
        out.push_str(&format!("  {file}\n"));
    }
    if options.vcs {
        out.push_str("It is a git repository.\n");
    }
    if !notes.is_empty() {
        out.push_str("\nNext:\n");
        for note in notes {
            out.push_str(&format!("  - {note}\n"));
        }
    }
    out
}

/// Writes the project and returns what to print about it.
fn create(options: &Options) -> Result<String, Error> {
    let vars = variables(options);
    let files = render(&options.kind, options.audited, &vars)?;
    let root = options
        .into
        .clone()
        .unwrap_or_else(|| PathBuf::from(&options.name));

    write_files(&root, &files)?;
    let mut written: Vec<&str> = files.keys().map(String::as_str).collect();
    if options.kind == "rust" {
        generate_lockfile(&root, options.vcs)?;
        written.push("Cargo.lock");
        written.sort_unstable();
    }
    if options.vcs {
        init_repository(&root, "git")?;
    }

    let notes = next_steps(options);
    Ok(creation_report(options, &root, &written, &notes))
}

/// What `quickening --help` prints, with every kind listed from `KINDS`.
fn usage() -> String {
    let kinds: Vec<&str> = KINDS.iter().map(|(kind, _)| *kind).collect();
    let choices = match kinds.split_last() {
        Some((last, [])) => (*last).to_string(),
        Some((last, rest)) => format!("{}, or {last}", rest.join(", ")),
        None => String::new(),
    };
    USAGE.replace("{kinds}", &choices)
}

/// What `quickening --version` prints.
fn version_line() -> String {
    format!("quickening {}", env!("CARGO_PKG_VERSION"))
}

/// What `quickening kinds` prints: one line per kind, `base` first, with its summary.
fn kinds_listing() -> String {
    KINDS
        .iter()
        .map(|(kind, summary)| format!("{kind:<12}{summary}\n"))
        .collect()
}

fn run(args: &[String]) -> Result<(), Error> {
    let text = match parse(args)? {
        Cli::Help => usage(),
        Cli::Version => format!("{}\n", version_line()),
        Cli::Kinds => kinds_listing(),
        Cli::New(options) => create(&options)?,
    };
    write_output(&mut io::stdout().lock(), &text)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        // Everything the command does happens before it prints, so a reader that stopped
        // reading leaves nothing undone and nobody to tell: exit cleanly.
        Err(Error::OutputClosed) => ExitCode::SUCCESS,
        Err(error) => {
            // The exit code reports the failure either way. If standard error can't be
            // written either, that exit code is the only report left.
            match writeln!(io::stderr().lock(), "error: {error}") {
                Ok(()) | Err(_) => ExitCode::FAILURE,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// Every kind, then every kind again with `--audited`.
    fn variants() -> impl Iterator<Item = (&'static str, bool)> {
        [false, true]
            .into_iter()
            .flat_map(|audited| KINDS.iter().map(move |(kind, _)| (*kind, audited)))
    }

    fn options(kind: &str) -> Options {
        match parse(&args(&[
            "new",
            "sample",
            "--kind",
            kind,
            "--glyph",
            "🌱",
            "--room",
            "the nursery",
        ])) {
            Ok(Cli::New(options)) => *options,
            other => panic!("expected new, got {other:?}"),
        }
    }

    #[test]
    fn every_kind_renders_with_no_unfilled_markers() {
        // render refuses any marker it can't fill, so rendering every kind is the check.
        // A `{{` can still appear in the output where a template wrote `{{{{`, such as a
        // workflow's `${{ github.ref }}`.
        for (kind, audited) in variants() {
            let vars = variables(&options(kind));
            render(kind, audited, &vars).unwrap_or_else(|e| panic!("{kind} {audited}: {e}"));
        }
    }

    #[test]
    fn every_generated_markdown_file_passes_the_first_line_heading_rule() {
        // markdownlint and rumdl both turn MD041 on by default, so a room that lints its
        // Markdown fails on a file whose first content isn't a level 1 heading (#59).
        // Both skip HTML comments and blank lines before it, as this does. A file that
        // can't start with a heading turns the rule off in one of those comments.
        for (kind, audited) in variants() {
            let files = render(kind, audited, &variables(&options(kind))).unwrap();
            let markdown: Vec<_> = files.iter().filter(|(p, _)| p.ends_with(".md")).collect();
            assert!(!markdown.is_empty(), "{kind}: no Markdown files");
            for (path, text) in markdown {
                let mut rest = text.trim_start();
                // Front matter comes before the heading, as rumdl's MD041 allows.
                if let Some(front) = rest.strip_prefix("---\n") {
                    let (_, after) = front
                        .split_once("\n---\n")
                        .unwrap_or_else(|| panic!("{kind}: {path} has unclosed front matter"));
                    rest = after.trim_start();
                }
                let mut disabled = false;
                while let Some(comment) = rest.strip_prefix("<!--") {
                    let (inside, after) = comment
                        .split_once("-->")
                        .unwrap_or_else(|| panic!("{kind}: {path} has an unclosed comment"));
                    let mut words = inside.split_whitespace();
                    disabled |= words.next() == Some("markdownlint-disable")
                        && words.any(|rule| rule == "MD041");
                    rest = after.trim_start();
                }
                let first = rest.lines().next().unwrap_or_default();
                assert!(
                    disabled || first.starts_with("# "),
                    "{kind}: {path} starts with {first:?}, not a level 1 heading"
                );
            }
        }
    }

    #[test]
    fn base_has_the_shared_files() {
        let vars = variables(&options("base"));
        let files = render("base", false, &vars).unwrap();
        for path in [
            "AGENTS.md",
            "CONTRIBUTING.md",
            ".assets/BRAND.md",
            "docs/decisions/README.md",
            "docs/decisions/_template.md",
            "docs/specs/_template.md",
            ".gitignore",
            ".editorconfig",
            ".gitattributes",
            ".markdownlint.jsonc",
            ".pre-commit-config.yaml",
            ".github/dependabot.yml",
            "README.md",
            ".github/ISSUE_TEMPLATE/grievance.yml",
            ".github/ISSUE_TEMPLATE/petition.yml",
            ".github/ISSUE_TEMPLATE/writ.yml",
            ".github/ISSUE_TEMPLATE/config.yml",
            ".github/pull_request_template.md",
        ] {
            assert!(files.contains_key(path), "missing {path}");
        }
        assert!(
            !files
                .keys()
                .any(|p| p.contains("dot-") || p.contains("_fragments") || p.ends_with(".append"))
        );
    }

    #[test]
    fn issue_forms_have_their_name_title_and_label() {
        let vars = variables(&options("base"));
        let files = render("base", false, &vars).unwrap();
        for (form, name, label) in [
            ("grievance", "Grievance (bug report)", Some("bug")),
            (
                "petition",
                "Petition (feature request)",
                Some("enhancement"),
            ),
            ("writ", "Writ (planned work)", None),
        ] {
            let content = &files[&format!(".github/ISSUE_TEMPLATE/{form}.yml")];
            assert!(content.starts_with(&format!("name: {name}\n")), "{form}");
            assert!(content.contains("\ndescription: "), "{form}");
            assert!(
                content.contains(&format!("\ntitle: \"{form}: \"\n")),
                "{form}"
            );
            assert!(content.contains("\nbody:\n"), "{form}");
            match label {
                Some(label) => {
                    assert!(
                        content.contains(&format!("\nlabels: [\"{label}\"]\n")),
                        "{form}"
                    );
                }
                None => assert!(!content.contains("\nlabels:"), "{form}"),
            }
        }
        assert!(
            files[".github/ISSUE_TEMPLATE/config.yml"].starts_with("blank_issues_enabled: false\n")
        );
    }

    /// Quickening uses the same `.github/` files and `.gitattributes` it writes, so they can't
    /// drift apart.
    #[test]
    fn quickenings_own_shared_files_match_what_it_generates() {
        let Ok(Cli::New(options)) = parse(&args(&["new", "quickening", "--kind", "rust"])) else {
            panic!("`new quickening --kind rust` should parse");
        };
        let files = render("rust", false, &variables(&options)).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let generated: Vec<_> = files
            .keys()
            // Quickening publishes no releases of its own yet, so it has no release workflow.
            .filter(|p| *p != ".github/workflows/release.yml")
            .filter(|p| {
                p.starts_with(".github/")
                    || *p == ".gitattributes"
                    || *p == ".markdownlint.jsonc"
                    || *p == ".pre-commit-config.yaml"
            })
            .collect();
        assert!(!generated.is_empty());
        for path in generated {
            let own = fs::read_to_string(root.join(path))
                .unwrap_or_else(|e| panic!("Quickening's own {path}: {e}"));
            if path == ".github/dependabot.yml" {
                // Quickening also watches the starting versions of every kind with a
                // package.json (docs/decisions/node-kinds.md): what it writes for a Rust project, then one npm
                // entry for each of those kinds, and nothing else.
                let extra = own.strip_prefix(files[path].as_str()).unwrap_or_else(|| {
                    panic!("Quickening's own {path} doesn't start with the template")
                });
                let node_kinds: Vec<&str> = TEMPLATES
                    .iter()
                    .filter_map(|(path, _)| path.strip_suffix("/package.json"))
                    .filter(|kind| !kind.contains('/'))
                    .collect();
                assert!(!node_kinds.is_empty());
                for kind in &node_kinds {
                    assert!(
                        extra.contains(&format!("directory: /templates/{kind}\n")),
                        "Quickening's own {path} doesn't watch templates/{kind}: {extra}"
                    );
                }
                assert_eq!(
                    extra.matches("- package-ecosystem: npm\n").count(),
                    node_kinds.len(),
                    "{extra}"
                );
                assert_eq!(
                    extra.matches("- package-ecosystem:").count(),
                    node_kinds.len(),
                    "{extra}"
                );
            } else {
                assert_eq!(
                    own, files[path],
                    "Quickening's own {path} differs from the template"
                );
            }
        }
    }

    #[test]
    fn kinds_layer_on_top_of_base() {
        let vars = variables(&options("rust"));
        let files = render("rust", false, &vars).unwrap();
        assert!(files[".gitignore"].contains(".env") && files[".gitignore"].contains("/target/"));
        assert!(files[".editorconfig"].contains("[*.rs]"));
        assert!(files["AGENTS.md"].contains("## Rust checks"));
        assert!(!files["AGENTS.md"].contains("Write the commands that run every check"));
        assert!(files.contains_key("Cargo.toml") && files.contains_key("src/main.rs"));

        let vars = variables(&options("typescript"));
        let files = render("typescript", false, &vars).unwrap();
        assert!(files[".gitignore"].contains("node_modules/"));
        assert!(
            !files[".gitignore"].contains("cdk"),
            "templates stay general: no one project's tooling"
        );
        assert!(files["AGENTS.md"].contains("## TypeScript checks"));
    }

    #[test]
    fn values_reach_the_brand_guide() {
        let vars = variables(&options("base"));
        let files = render("base", false, &vars).unwrap();
        assert!(files[".assets/BRAND.md"].contains("| **Room** | _the nursery_ |"));
        assert!(files[".assets/BRAND.md"].contains("| **Hook** | _to be decided_ |"));
    }

    #[test]
    fn left_out_values_read_cleanly() {
        let Ok(Cli::New(options)) = parse(&args(&["new", "sample"])) else {
            panic!("`new sample` should parse");
        };
        let brand = &render("base", false, &variables(&options)).unwrap()[".assets/BRAND.md"];
        assert!(brand.contains("| **Room** | _to be decided_ |"), "{brand}");
        assert!(
            !brand.contains("*_") && !brand.contains("_*"),
            "no nested emphasis: {brand}"
        );
        let voice = brand
            .lines()
            .find(|line| line.starts_with("- The GitHub description"))
            .unwrap();
        assert!(!voice.contains("to be decided"), "{voice}");
    }

    #[test]
    fn theme_rules_link_to_the_master_guide_in_muniment_whatever_the_owner() {
        // The rules are the estate's, so the link doesn't follow --owner (Muniment's
        // brand-guide.md).
        let mut options = options("base");
        options.owner = "someone".into();
        let vars = variables(&options);
        let files = render("base", false, &vars).unwrap();
        let link = "https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules";
        for path in ["AGENTS.md", ".assets/BRAND.md"] {
            assert!(files[path].contains(link), "{path} doesn't link to {link}");
        }
        assert!(files["AGENTS.md"].contains("## Theme rules"));
        assert!(!files["AGENTS.md"].contains("Identity rules"));
    }

    #[test]
    fn dot_prefix_becomes_a_dot() {
        assert_eq!(output_path("dot-assets/BRAND.md"), ".assets/BRAND.md");
        assert_eq!(output_path("dot-gitignore"), ".gitignore");
        assert_eq!(output_path("docs/dotted.md"), "docs/dotted.md");
    }

    #[test]
    fn names_must_be_plain() {
        for bad in ["Sample", "1sample", "sam_ple", "sample-", "sam--ple", ""] {
            assert!(
                parse(&args(&["new", bad])).is_err(),
                "{bad:?} should be refused"
            );
        }
        assert!(parse(&args(&["new", "hedge-witch2"])).is_ok());
    }

    #[test]
    fn unsafe_text_is_refused() {
        assert!(parse(&args(&["new", "sample", "--hook", "a | b"])).is_err());
        assert!(parse(&args(&["new", "sample", "--room", "{{name}}"])).is_err());
        assert!(parse(&args(&["new", "sample", "--kind", "go"])).is_err());
        assert!(parse(&args(&["new", "sample", "--glyph"])).is_err());
    }

    #[test]
    fn repo_defaults_to_the_name_and_is_validated() {
        assert_eq!(variables(&options("base"))["repo"], "sample");

        let Ok(Cli::New(options)) = parse(&args(&["new", "sample", "--repo", "sample-mcp"])) else {
            panic!("--repo sample-mcp should be accepted");
        };
        let vars = variables(&options);
        assert_eq!(vars["repo"], "sample-mcp");
        let files = render("base", false, &vars).unwrap();
        assert!(
            files[".github/ISSUE_TEMPLATE/config.yml"]
                .contains("https://github.com/vixygrey/sample-mcp/security/advisories/new")
        );

        for bad in ["", ".", "..", "has space", "a/b", &"x".repeat(101)] {
            assert!(
                parse(&args(&["new", "sample", "--repo", bad])).is_err(),
                "{bad:?} should be refused"
            );
        }
        assert!(parse(&args(&["new", "sample", "--repo", "Dot.ted_Name-2"])).is_ok());
    }

    #[test]
    fn prose_uses_the_display_name_and_identifiers_use_the_name() {
        assert_eq!(derived_display_name("hedge-witch"), "Hedge-witch");

        for (kind, _) in KINDS {
            for (extra, display) in [(None, "Sample"), (Some("SampLe Co"), "SampLe Co")] {
                let mut list = vec!["new", "sample", "--kind", kind];
                if let Some(extra) = extra {
                    list.extend(["--display-name", extra]);
                }
                let Ok(Cli::New(options)) = parse(&args(&list)) else {
                    panic!("{list:?} should parse");
                };
                let files = render(kind, false, &variables(&options)).unwrap();
                let brand = &files[".assets/BRAND.md"];
                assert!(
                    brand.starts_with(&format!("# {display} brand guide\n")),
                    "{kind}"
                );
                assert!(
                    brand.contains(&format!("| **Name** | {display} |")),
                    "{kind}"
                );
                assert!(brand.contains("`sample-masthead.png`"), "{kind}");
                assert!(
                    files["AGENTS.md"].contains(&format!("{display} is a room in the estate")),
                    "{kind}"
                );
                assert!(
                    files[".github/ISSUE_TEMPLATE/grievance.yml"]
                        .contains(&format!("Something in {display} behaves wrongly")),
                    "{kind}"
                );
                assert!(
                    files["docs/decisions/README.md"]
                        .contains(&format!("{display}'s current decision")),
                    "{kind}"
                );
                match *kind {
                    "rust" => assert!(files["Cargo.toml"].contains("name = \"sample\"")),
                    "typescript" => {
                        assert!(files["package.json"].contains("\"name\": \"sample\""));
                    }
                    _ => {}
                }
            }
        }
        assert!(parse(&args(&["new", "sample", "--display-name", "a | b"])).is_err());
        assert!(parse(&args(&["new", "sample", "--display-name", " "])).is_err());
    }

    #[test]
    fn fill_escapes_and_fills_markers_in_one_pass() {
        let vars: BTreeMap<&str, String> = [("name", "sample".to_string())].into();
        let fragments: BTreeMap<String, String> = [
            (
                "greeting".to_string(),
                "hi {{name}}, ${{{{ x }}".to_string(),
            ),
            ("nested".to_string(), "{{fragment:greeting}}".to_string()),
            ("empty".to_string(), String::new()),
        ]
        .into();
        let fill = |text: &str| fill(text, &fragments, &vars);

        assert_eq!(
            fill("run: ${{{{ github.ref }}").unwrap(),
            "run: ${{ github.ref }}"
        );
        assert_eq!(fill("{{{{name}}").unwrap(), "{{name}}");
        assert_eq!(fill("{{{{{{name}}").unwrap(), "{{sample");
        assert_eq!(fill("{{name}}: }} stays").unwrap(), "sample: }} stays");
        assert_eq!(
            fill("{{fragment:greeting}}").unwrap(),
            "hi sample, ${{ x }}"
        );
        assert_eq!(fill("no markers").unwrap(), "no markers");
        // An empty fragment alone on its line takes the line with it, and only then.
        assert_eq!(fill("a\n{{fragment:empty}}\nb").unwrap(), "a\nb");
        assert_eq!(fill("{{fragment:empty}}\nb").unwrap(), "b");
        assert_eq!(fill("a {{fragment:empty}}\nb").unwrap(), "a \nb");
        assert_eq!(fill("a\n{{fragment:empty}} b").unwrap(), "a\n b");

        assert_eq!(fill("a {{nope}} b").unwrap_err(), "{{nope}}");
        assert_eq!(fill("a {{name\nb").unwrap_err(), "{{name");
        assert_eq!(fill("{{{name}}").unwrap_err(), "{{{name}}");
        assert_eq!(
            fill("{{fragment:missing}}").unwrap_err(),
            "{{fragment:missing}}"
        );
        assert_eq!(
            fill("{{fragment:nested}}").unwrap_err(),
            "{{fragment:greeting}}"
        );
    }

    #[test]
    fn values_are_never_read_as_markers() {
        let vars: BTreeMap<&str, String> =
            [("a", "{{b}}".to_string()), ("b", "filled".to_string())].into();
        assert_eq!(fill("{{a}}", &BTreeMap::new(), &vars).unwrap(), "{{b}}");
    }

    #[test]
    fn kinds_come_from_the_template_folders() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let on_disk = layout::kinds(&root).unwrap();
        let built: Vec<layout::Kind> = KINDS
            .iter()
            .zip(KIND_LAYERS)
            .map(|((kind, summary), (layered, layers))| {
                assert_eq!(kind, layered);
                layout::Kind {
                    name: kind.to_string(),
                    summary: summary.to_string(),
                    layers: layers.iter().map(|layer| layer.to_string()).collect(),
                }
            })
            .collect();
        assert_eq!(built, on_disk);
        assert_eq!(KINDS[0].0, "base");

        let on_disk: Vec<String> = layout::files(&root)
            .unwrap()
            .iter()
            .map(|file| {
                let relative = file.strip_prefix(&root).unwrap().to_str().unwrap();
                relative.replace('\\', "/")
            })
            .filter(|path| {
                !path.ends_with(&format!("/{}", layout::KIND_FILE))
                    && !path.ends_with(&format!("/{}", layout::LAYERS_FILE))
            })
            .collect();
        let embedded: Vec<&str> = TEMPLATES.iter().map(|(path, _)| *path).collect();
        assert_eq!(
            embedded, on_disk,
            "every template except _kind.md and _layers.md is embedded"
        );
    }

    #[test]
    fn kinds_are_built_from_their_shared_layers() {
        let layers = |kind: &str| {
            KIND_LAYERS
                .iter()
                .find(|(name, _)| *name == kind)
                .map(|(_, layers)| layers.to_vec())
                .unwrap()
        };
        assert_eq!(layers("base"), ["base"]);
        assert_eq!(layers("rust"), ["base", "rust"]);
        assert_eq!(layers("typescript"), ["base", "_layers/node", "typescript"]);

        // The node layer's files reach a TypeScript project, with nothing of its own left out.
        let files = render("typescript", false, &variables(&options("typescript"))).unwrap();
        let names: Vec<&str> = files.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                ".assets/BRAND.md",
                ".editorconfig",
                ".gitattributes",
                ".github/ISSUE_TEMPLATE/config.yml",
                ".github/ISSUE_TEMPLATE/grievance.yml",
                ".github/ISSUE_TEMPLATE/petition.yml",
                ".github/ISSUE_TEMPLATE/writ.yml",
                ".github/dependabot.yml",
                ".github/pull_request_template.md",
                ".github/workflows/ci.yml",
                ".gitignore",
                ".markdownlint.jsonc",
                ".pre-commit-config.yaml",
                ".prettierignore",
                ".prettierrc.json",
                "AGENTS.md",
                "CONTRIBUTING.md",
                "README.md",
                "docs/decisions/README.md",
                "docs/decisions/_template.md",
                "docs/specs/_template.md",
                "eslint.config.js",
                "mise.toml",
                "package.json",
                "pnpm-workspace.yaml",
                "src/index.ts",
                "tsconfig.json",
            ]
        );
        assert!(files[".editorconfig"].contains("[*.{ts,tsx,mts,cts,js,mjs,cjs}]"));
        assert!(files[".gitignore"].contains("node_modules/"));
        assert!(!names.iter().any(|name| name.contains("_layers")));
    }

    #[test]
    fn a_bad_template_layout_is_refused_with_a_reason() {
        let root = std::env::temp_dir().join(format!("quickening-layout-{}", std::process::id()));
        let reset = |kinds: &[(&str, Option<&str>)]| {
            let _ = fs::remove_dir_all(&root);
            for (kind, summary) in kinds {
                fs::create_dir_all(root.join(kind)).unwrap();
                if let Some(summary) = summary {
                    fs::write(root.join(kind).join(layout::KIND_FILE), summary).unwrap();
                }
            }
        };

        reset(&[
            ("zig", Some("Zig\n")),
            ("base", Some("Base\n")),
            ("go", Some("Go")),
        ]);
        let names: Vec<String> = layout::kinds(&root)
            .unwrap()
            .into_iter()
            .map(|k| k.name)
            .collect();
        assert_eq!(names, ["base", "go", "zig"]);

        // Shared layers: a kind names them in _layers.md, and each must exist.
        let layer =
            |name: &str| fs::create_dir_all(root.join(layout::LAYERS_DIR).join(name)).unwrap();
        reset(&[("base", Some("Base")), ("go", Some("Go"))]);
        layer("node");
        layer("web");
        fs::write(root.join("go").join(layout::LAYERS_FILE), "node web\n").unwrap();
        let go = layout::kinds(&root)
            .unwrap()
            .into_iter()
            .find(|k| k.name == "go")
            .unwrap();
        assert_eq!(go.layers, ["base", "_layers/node", "_layers/web", "go"]);

        for (layers_md, reason) in [
            ("missing\n", "no _layers/missing/ folder"),
            ("node node\n", "names `node` twice"),
            ("\n", "exactly one line"),
            ("node\nweb\n", "exactly one line"),
        ] {
            fs::write(root.join("go").join(layout::LAYERS_FILE), layers_md).unwrap();
            let error = layout::kinds(&root).unwrap_err();
            assert!(error.contains(reason), "{layers_md:?}: {error}");
        }

        reset(&[("base", Some("Base"))]);
        layer("node");
        fs::write(root.join("base").join(layout::LAYERS_FILE), "node\n").unwrap();
        assert!(
            layout::kinds(&root)
                .unwrap_err()
                .contains("builds on nothing")
        );

        reset(&[("base", Some("Base"))]);
        layer("node");
        fs::write(
            root.join(layout::LAYERS_DIR)
                .join("node")
                .join(layout::KIND_FILE),
            "x",
        )
        .unwrap();
        assert!(layout::kinds(&root).unwrap_err().contains("is not a kind"));

        reset(&[("base", Some("Base"))]);
        layer("Node");
        assert!(
            layout::kinds(&root)
                .unwrap_err()
                .contains("can't be a shared layer")
        );

        for (kinds, reason) in [
            (
                &[("base", Some("Base")), ("go", None)][..],
                "needs a _kind.md",
            ),
            (&[("go", Some("Go"))][..], "has no `base` folder"),
            (&[("base", Some(""))][..], "exactly one non-empty line"),
            (
                &[("base", Some("one\ntwo"))][..],
                "exactly one non-empty line",
            ),
            (
                &[("base", Some("Base")), ("Go", Some("Go"))][..],
                "can't be a kind's folder",
            ),
        ] {
            reset(kinds);
            let error = layout::kinds(&root).unwrap_err();
            assert!(error.contains(reason), "{kinds:?}: {error}");
        }

        reset(&[("base", Some("Base"))]);
        fs::write(root.join("stray.md"), "").unwrap();
        assert!(layout::kinds(&root).unwrap_err().contains("is a file"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn rust_projects_start_on_quickenings_pinned_release() {
        assert_eq!(
            layout::pinned_release(include_str!("../rust-toolchain.toml")).unwrap(),
            (RUST_TOOLCHAIN.to_string(), RUST_VERSION.to_string())
        );
        let files = render("rust", false, &variables(&options("rust"))).unwrap();
        assert!(
            files["rust-toolchain.toml"].contains(&format!("channel = \"{RUST_TOOLCHAIN}\"\n"))
        );
        assert!(files["Cargo.toml"].contains(&format!("rust-version = \"{RUST_VERSION}\"\n")));
        for (kind, ecosystems) in [
            ("base", &["github-actions", "pre-commit"][..]),
            (
                "rust",
                &["cargo", "rust-toolchain", "github-actions", "pre-commit"][..],
            ),
            ("typescript", &["npm", "github-actions", "pre-commit"][..]),
        ] {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            let Some(dependabot) = files.get(".github/dependabot.yml") else {
                assert!(ecosystems.is_empty(), "{kind} has no dependabot.yml");
                continue;
            };
            assert!(
                !ecosystems.is_empty(),
                "{kind} shouldn't have a dependabot.yml"
            );
            let found: Vec<&str> = dependabot
                .lines()
                .filter_map(|line| line.trim().strip_prefix("- package-ecosystem: "))
                .collect();
            assert_eq!(found, ecosystems, "{kind}");
        }
    }

    #[test]
    fn only_a_quoted_release_can_be_pinned() {
        let pin =
            |channel: &str| layout::pinned_release(&format!("[toolchain]\nchannel = {channel}\n"));
        assert_eq!(
            pin("\"1.100.1\"").unwrap(),
            ("1.100.1".into(), "1.100".into())
        );
        for bad in [
            "\"stable\"",
            "\"1.100\"",
            "\"1.100.0-nightly\"",
            "1.100.1",
            "\"\"",
        ] {
            assert!(pin(bad).is_err(), "{bad} should be refused");
        }
        assert!(layout::pinned_release("[toolchain]\n").is_err());
        assert!(layout::pinned_release("channel = \"1.1.1\"\nchannel = \"1.1.2\"\n").is_err());
    }

    #[test]
    fn a_new_rust_project_gets_a_lockfile() {
        let root = std::env::temp_dir().join(format!("quickening-lockfile-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let files = render("rust", false, &variables(&options("rust"))).unwrap();
        write_files(&root, &files).unwrap();
        generate_lockfile(&root, false).unwrap();
        let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
        assert!(lock.contains("name = \"sample\""), "{lock}");

        fs::write(root.join("Cargo.toml"), "not toml [").unwrap();
        let error = generate_lockfile(&root, true).unwrap_err();
        assert!(
            matches!(
                error,
                Error::Lockfile {
                    repo_pending: true,
                    ..
                }
            ),
            "{error:?}"
        );
        let message = error.to_string();
        assert!(
            message.contains("rustup toolchain install") && message.contains(INIT_COMMAND),
            "{message}"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn help_works_after_a_command() {
        for list in [
            &["new", "--help"][..],
            &["new", "-h"],
            &["new", "sample", "--kind", "rust", "--help"],
            &["new", "Not A Valid Name", "-h"],
            &["kinds", "--help"],
            &["kinds", "-h"],
        ] {
            assert_eq!(parse(&args(list)).ok(), Some(Cli::Help), "{list:?}");
        }
        let Ok(Cli::New(options)) = parse(&args(&["new", "sample", "--hook", "--help"])) else {
            panic!("--help as the value of --hook is a value, not a request for help");
        };
        assert_eq!(options.hook.as_deref(), Some("--help"));
        assert!(parse(&args(&["kinds", "extra"])).is_err());
        assert_eq!(parse(&args(&["kinds"])).ok(), Some(Cli::Kinds));
    }

    #[test]
    fn the_repository_is_git_on_main_and_a_missing_or_failing_git_is_an_error() {
        let root = std::env::temp_dir().join(format!("quickening-repo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        // `false` stands in for a git that is installed but fails.
        for (git, detail) in [
            ("quickening-test-no-such-program", "git isn't installed"),
            ("false", "`git init -b main` failed"),
        ] {
            let error = init_repository(&root, git).unwrap_err();
            assert!(matches!(error, Error::RepoInit { .. }), "{error:?}");
            let message = error.to_string();
            assert!(
                message.contains(detail) && message.contains("--no-vcs"),
                "{message}"
            );
            assert!(!root.join(".git").exists());
        }

        init_repository(&root, "git").unwrap();
        let head = fs::read_to_string(root.join(".git/HEAD")).unwrap();
        assert_eq!(head.trim(), "ref: refs/heads/main");
        fs::remove_dir_all(&root).unwrap();

        for flag in ["--no-vcs", "--no-git"] {
            let Ok(Cli::New(options)) = parse(&args(&["new", "sample", flag])) else {
                panic!("{flag} should parse");
            };
            assert!(!options.vcs, "{flag}");
        }
    }

    #[test]
    fn gitattributes_suit_each_kind() {
        for (kind, present, absent) in [
            (
                "base",
                &[
                    "* text=auto eol=lf",
                    "*.md diff=markdown",
                    "*.png binary",
                    "*.woff2 binary",
                ][..],
                &["*.rs diff=rust", "Cargo.lock", "pnpm-lock.yaml"][..],
            ),
            (
                "rust",
                &[
                    "* text=auto eol=lf",
                    "*.rs diff=rust",
                    "Cargo.lock linguist-generated=true",
                ][..],
                &["pnpm-lock.yaml"][..],
            ),
            (
                "typescript",
                &[
                    "* text=auto eol=lf",
                    "pnpm-lock.yaml linguist-generated=true",
                ][..],
                &["*.rs diff=rust", "Cargo.lock"][..],
            ),
        ] {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            let lines: Vec<&str> = files[".gitattributes"].lines().collect();
            for line in present {
                assert!(lines.contains(line), "{kind}: missing {line}");
            }
            for text in absent {
                assert!(
                    !lines.iter().any(|l| l.contains(text)),
                    "{kind}: has {text}"
                );
            }
        }
    }

    #[test]
    fn appends_are_separated_by_exactly_one_blank_line() {
        for earlier in ["a", "a\n", "a\n\n", "a\n\n\n"] {
            let mut file = earlier.to_string();
            append(&mut file, "b\n");
            assert_eq!(file, "a\n\nb\n", "after {earlier:?}");
        }
        let mut empty = String::new();
        append(&mut empty, "b\n");
        assert_eq!(empty, "b\n");

        let files = render("rust", false, &variables(&options("rust"))).unwrap();
        assert!(files[".gitignore"].contains("tmp/\n\n# Rust / Cargo\n"));
    }

    #[test]
    fn version_and_kinds_print_what_they_should() {
        for flag in ["--version", "-V"] {
            assert_eq!(parse(&args(&[flag])).ok(), Some(Cli::Version), "{flag}");
        }
        assert_eq!(
            version_line(),
            format!("quickening {}", env!("CARGO_PKG_VERSION"))
        );

        let listing = kinds_listing();
        let lines: Vec<&str> = listing.lines().collect();
        assert_eq!(lines.len(), KINDS.len());
        assert!(lines[0].starts_with("base "), "{listing}");
        for ((kind, summary), line) in KINDS.iter().zip(&lines) {
            assert_eq!(*line, format!("{kind:<12}{summary}"));
        }
    }

    #[test]
    fn into_puts_the_project_where_asked() {
        let root = std::env::temp_dir().join(format!("quickening-into-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let into = root.to_str().unwrap();

        // An empty directory that already exists is fine.
        let Ok(Cli::New(options)) = parse(&args(&["new", "sample", "--into", into, "--no-vcs"]))
        else {
            panic!("--into should parse");
        };
        create(&options).unwrap();
        assert!(root.join("AGENTS.md").is_file() && root.join(".gitattributes").is_file());
        assert!(
            !Path::new("sample").exists(),
            "nothing is written under the project name"
        );

        // A second run refuses the now non-empty directory and names it.
        let error = create(&options).unwrap_err();
        assert!(
            matches!(&error, Error::NotEmpty(path) if path == &root),
            "{error:?}"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_readme_leaves_out_what_is_not_decided() {
        let readme = |list: &[&str]| {
            let Ok(Cli::New(options)) = parse(&args(list)) else {
                panic!("{list:?} should parse");
            };
            render("base", false, &variables(&options)).unwrap()["README.md"].clone()
        };

        let full = readme(&[
            "new",
            "sample",
            "--glyph",
            "🌿",
            "--hook",
            "Tend what grows.",
            "--description",
            "Sample does a thing.",
        ]);
        assert!(
            full.contains("\n# 🌿 Sample\n\n**Tend what grows.**\n\nSample does a thing.\n"),
            "{full}"
        );
        assert!(full.contains("(.assets/sample-masthead.png)"));

        let bare = readme(&["new", "sample"]);
        assert!(bare.contains("\n# Sample\n"), "{bare}");
        assert!(bare.contains("<!-- The hook"), "{bare}");
        assert!(!bare.contains("to be decided"), "{bare}");
        assert!(
            bare.contains("[AGENTS.md](AGENTS.md)")
                && bare.contains("[docs/decisions/](docs/decisions/)")
        );
    }

    /// The version `package` (a package.json) pins `name` to, which must be an exact `x.y.z`.
    /// Tests check that a tool is pinned, not to which version, so Dependabot's bumps pass.
    fn pinned<'a>(package: &'a str, name: &str) -> &'a str {
        let key = format!("\"{name}\": \"");
        let start = package
            .find(&key)
            .unwrap_or_else(|| panic!("package.json doesn't list {name}: {package}"))
            + key.len();
        let rest = &package[start..];
        let version = &rest[..rest.find('"').unwrap()];
        let parts: Vec<&str> = version.split('.').collect();
        assert!(
            parts.len() == 3
                && parts
                    .iter()
                    .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())),
            "{name} is pinned to {version}, not an exact x.y.z version"
        );
        version
    }

    #[test]
    fn typescript_projects_use_pnpm_mise_and_pinned_tools() {
        let files = render("typescript", false, &variables(&options("typescript"))).unwrap();
        let package = &files["package.json"];
        for name in [
            "@types/node",
            "typescript",
            "eslint",
            "typescript-eslint",
            "prettier",
        ] {
            pinned(package, name);
        }
        // typescript-eslint doesn't accept TypeScript 7 yet, so TypeScript stays on 6.x.
        assert!(pinned(package, "typescript").starts_with("6."), "{package}");
        assert!(
            !package.contains('^') && !package.contains('~'),
            "exact versions only"
        );
        let mise = &files["mise.toml"];
        assert!(
            mise.contains("node = \"26\"\n") && mise.contains("pnpm = \"12\"\n"),
            "{mise}"
        );
        let tsconfig = &files["tsconfig.json"];
        for option in [
            "\"types\": [\"node\"]",
            "\"verbatimModuleSyntax\": true",
            "\"erasableSyntaxOnly\": true",
            "\"rewriteRelativeImportExtensions\": true",
        ] {
            assert!(tsconfig.contains(option), "missing {option}");
        }
        let agents = &files["AGENTS.md"];
        assert!(
            agents.contains("pnpm typecheck") && agents.contains("pnpm install --frozen-lockfile")
        );
        assert!(!agents.contains("npm ci") && !agents.contains("npm run"));
        for kind in ["base", "rust"] {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            assert!(!files.contains_key("mise.toml"), "{kind} has no mise.toml");
        }
    }

    #[test]
    fn env_example_is_not_ignored() {
        let files = render("base", false, &variables(&options("base"))).unwrap();
        let lines: Vec<&str> = files[".gitignore"].lines().collect();
        let ignore = lines.iter().position(|l| *l == ".env.*").unwrap();
        let keep = lines.iter().position(|l| *l == "!.env.example").unwrap();
        assert!(
            keep > ignore,
            "the exception must come after the pattern it overrides"
        );
    }

    #[test]
    fn web_projects_are_static_sites_with_checks() {
        let Ok(Cli::New(options)) = parse(&args(&[
            "new",
            "sample",
            "--kind",
            "web",
            "--display-name",
            "R&D <Lab>",
        ])) else {
            panic!("--kind web should parse");
        };
        let files = render("web", false, &variables(&options)).unwrap();
        for path in [
            "site/index.html",
            "site/styles.css",
            "site/main.js",
            "package.json",
            "tsconfig.json",
            ".htmlvalidate.json",
            ".stylelintrc.json",
            "mise.toml",
            ".github/dependabot.yml",
        ] {
            assert!(files.contains_key(path), "missing {path}");
        }
        assert!(
            !files.contains_key("src/index.ts"),
            "nothing from the typescript kind"
        );
        let html = &files["site/index.html"];
        assert!(
            html.contains("<title>R&amp;D &lt;Lab&gt;</title>"),
            "{html}"
        );
        assert!(html.contains("<script type=\"module\" src=\"main.js\"></script>"));
        let package = &files["package.json"];
        for name in [
            "html-validate",
            "prettier",
            "stylelint",
            "stylelint-config-standard",
            "typescript",
        ] {
            pinned(package, name);
        }
        assert!(files["tsconfig.json"].contains("\"checkJs\": true"));
        assert!(files[".editorconfig"].contains("[*.{html,css}]"));
        assert!(
            files["AGENTS.md"].contains("## Web checks")
                && files["AGENTS.md"].contains("pnpm check")
        );
        assert_eq!(
            escape_html("a&b<c>\"d'{e}"),
            "a&amp;b&lt;c&gt;&quot;d&#39;&#123;e&#125;"
        );
    }

    #[test]
    fn sveltekit_projects_build_a_static_site() {
        let Ok(Cli::New(options)) = parse(&args(&[
            "new",
            "sample",
            "--kind",
            "sveltekit",
            "--display-name",
            "R&D {Lab}",
        ])) else {
            panic!("--kind sveltekit should parse");
        };
        let files = render("sveltekit", false, &variables(&options)).unwrap();
        for path in [
            "package.json",
            "vite.config.ts",
            "tsconfig.json",
            "src/app.html",
            "src/app.d.ts",
            "src/routes/+layout.ts",
            "src/routes/+page.svelte",
            "src/lib/greeting.ts",
            "src/lib/greeting.test.ts",
            "mise.toml",
            ".github/dependabot.yml",
        ] {
            assert!(files.contains_key(path), "missing {path}");
        }
        assert!(
            !files.contains_key("svelte.config.js"),
            "SvelteKit 3 reads vite.config.ts"
        );
        assert!(
            !files.contains_key("src/index.ts"),
            "nothing from the typescript kind"
        );
        assert!(files["vite.config.ts"].contains("adapter: adapter()"));
        assert!(files["tsconfig.json"].contains("\"extends\": \"$app/tsconfig\""));
        assert!(files["src/routes/+layout.ts"].contains("export const prerender = true;"));
        let page = &files["src/routes/+page.svelte"];
        assert!(page.contains("<h1>R&amp;D &#123;Lab&#125;</h1>"), "{page}");
        assert!(page.contains("from \"#lib/greeting.ts\""));
        let package = &files["package.json"];
        for name in [
            "@sveltejs/kit",
            "@sveltejs/adapter-static",
            "svelte",
            "typescript",
        ] {
            pinned(package, name);
        }
        assert!(package.contains("\"#lib/*\": \"./src/lib/*\""), "{package}");
        assert!(files[".gitignore"].contains(".svelte-kit/\nbuild/\n"));
        assert!(files["AGENTS.md"].contains("## SvelteKit checks"));
    }

    #[test]
    fn astro_projects_build_a_static_site() {
        let Ok(Cli::New(options)) = parse(&args(&[
            "new",
            "sample",
            "--kind",
            "astro",
            "--display-name",
            "R&D {Lab}",
        ])) else {
            panic!("--kind astro should parse");
        };
        let files = render("astro", false, &variables(&options)).unwrap();
        for path in [
            "package.json",
            "astro.config.mjs",
            "vitest.config.ts",
            "tsconfig.json",
            "src/pages/index.astro",
            "src/lib/greeting.ts",
            "src/lib/greeting.test.ts",
            "mise.toml",
            ".github/dependabot.yml",
        ] {
            assert!(files.contains_key(path), "missing {path}");
        }
        assert!(
            !files.contains_key("src/index.ts"),
            "nothing from the typescript kind"
        );
        assert!(files["tsconfig.json"].contains("\"extends\": \"astro/tsconfigs/strict\""));
        assert!(
            files["vitest.config.ts"].starts_with("/// <reference types=\"vitest/config\" />\n")
        );
        let page = &files["src/pages/index.astro"];
        assert!(page.contains("<h1>R&amp;D &#123;Lab&#125;</h1>"), "{page}");
        let package = &files["package.json"];
        for name in ["astro", "@astrojs/check", "typescript", "vitest"] {
            pinned(package, name);
        }
        assert!(
            files[".gitignore"].contains(".astro/\n") && files[".gitignore"].contains("dist/\n")
        );
        assert!(files[".editorconfig"].contains("[*.{astro,html,css}]"));
        assert!(files["AGENTS.md"].contains("## Astro checks"));
    }

    #[test]
    fn help_lists_every_kind() {
        let text = usage();
        let line = text
            .lines()
            .find(|line| line.trim_start().starts_with("--kind"))
            .unwrap();
        for (kind, _) in KINDS {
            assert!(line.contains(kind), "--kind doesn't list {kind}: {line}");
        }
        assert!(line.contains(", or "), "{line}");
        assert!(!text.contains("{kinds}"));
    }

    #[test]
    fn next_steps_end_with_the_github_setup() {
        let Ok(Cli::New(options)) = parse(&args(&[
            "new",
            "sample",
            "--owner",
            "someone",
            "--repo",
            "sample-site",
        ])) else {
            panic!("should parse");
        };
        let steps = next_steps(&options);
        let github: Vec<&String> = steps.iter().rev().take(5).rev().collect();
        assert!(github[0].contains("gh repo create someone/sample-site --private --source ."));
        assert!(
            github[1].contains("pre-commit install --hook-type pre-commit --hook-type pre-push")
                && github[1].contains("git push -u origin main")
        );
        assert!(github[2].contains("repos/someone/sample-site/private-vulnerability-reporting"));
        assert!(
            github[3].contains("repos/someone/sample-site -F allow_merge_commit=true")
                && github[3].contains("-F allow_squash_merge=false -F allow_rebase_merge=false")
        );
        assert!(github[4].contains("signed commits") && github[4].contains("no bypass actors"));
        // Every kind has a CI workflow, `base` included, so its `Checks` job is required.
        assert!(github[4].contains("`Checks` job"), "{}", github[4]);
    }

    #[test]
    fn every_kind_asks_for_its_checks_to_be_required() {
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            assert!(files.contains_key(".github/workflows/ci.yml"), "{kind}");
            let steps = next_steps(&options(kind));
            let ruleset = steps.last().unwrap();
            assert!(ruleset.contains("`Checks` job"), "{kind}: {ruleset}");
        }
    }

    #[test]
    fn every_kind_lands_with_merge_commits() {
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            assert!(
                !files.contains_key(".github/workflows/land.yml"),
                "{kind}: GitHub lands pull requests, with no workflow (Muniment's landing.md)"
            );
            // AGENTS.md leaves landing to CONTRIBUTING.md, which has the rules.
            assert!(files["CONTRIBUTING.md"].contains("merge commit"), "{kind}");
            for path in ["AGENTS.md", "CONTRIBUTING.md"] {
                assert!(!files[path].contains("`Land`"), "{kind}: {path}");
            }
            assert!(files["CONTRIBUTING.md"].contains("git bisect --first-parent"));
        }
    }

    /// The script of the CI step that refuses merge commits in a pull request.
    fn merge_commit_check(workflow: &str) -> String {
        let step = workflow
            .split("      - name: No merge commits in the pull request\n")
            .nth(1)
            .expect("a step that refuses merge commits");
        assert!(step.starts_with("        if: github.event_name == 'pull_request'\n"));
        assert!(step.contains("          BASE_REF: ${{ github.event.pull_request.base.ref }}\n"));
        assert!(step.contains("          HEAD: ${{ github.event.pull_request.head.sha }}\n"));
        step.split("        run: |\n")
            .nth(1)
            .unwrap()
            .lines()
            .map_while(|line| line.strip_prefix("          "))
            .flat_map(|line| [line, "\n"])
            .collect()
    }

    #[test]
    fn every_kinds_ci_refuses_merge_commits_in_a_pull_request() {
        let root = std::env::temp_dir().join(format!("quickening-merges-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let git = |list: &[&str]| -> String {
            let output = Command::new("git")
                .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(list)
                .current_dir(&root)
                .output()
                .unwrap();
            assert!(output.status.success(), "{list:?}: {output:?}");
            String::from_utf8(output.stdout).unwrap().trim().to_string()
        };
        let commit = |message: &str| {
            git(&["commit", "--quiet", "--allow-empty", "-m", message]);
        };
        git(&["init", "--quiet", "--initial-branch=main"]);
        commit("first");
        git(&["switch", "--quiet", "-c", "landed"]);
        commit("landed");
        git(&["switch", "--quiet", "main"]);
        // How a pull request lands: main itself has merge commits, which must not count.
        git(&["merge", "--quiet", "--no-ff", "--no-edit", "landed"]);
        git(&["update-ref", "refs/remotes/origin/main", "main"]);
        git(&["switch", "--quiet", "-c", "rebased"]);
        commit("change");
        let rebased = git(&["rev-parse", "HEAD"]);
        // The same change on an older main, kept current by merging main into it.
        git(&["switch", "--quiet", "-c", "merged", "main~1"]);
        commit("change");
        git(&["merge", "--quiet", "--no-ff", "--no-edit", "main"]);
        let merged = git(&["rev-parse", "HEAD"]);

        let mut checked = 0;
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            let Some(workflow) = files.get(".github/workflows/ci.yml") else {
                continue;
            };
            assert!(workflow.contains("          fetch-depth: 0\n"), "{kind}");
            let script = merge_commit_check(workflow);
            let run = |head: &str, base: &str| {
                Command::new("bash")
                    .args(["-e", "-c", &script])
                    .env("BASE_REF", base)
                    .env("HEAD", head)
                    .current_dir(&root)
                    .output()
                    .unwrap()
            };
            let clean = run(&rebased, "main");
            assert!(clean.status.success(), "{kind}: {clean:?}");
            let refused = run(&merged, "main");
            assert!(!refused.status.success(), "{kind}: {refused:?}");
            let said = String::from_utf8(refused.stdout).unwrap();
            assert!(said.contains(&merged[..7]), "{kind}: {said}");
            assert!(said.contains("Rebase the branch"), "{kind}: {said}");
            // A base that can't be read fails the check instead of passing it.
            assert!(!run(&rebased, "missing").status.success(), "{kind}");
            checked += 1;
        }
        assert!(checked > 0);
        fs::remove_dir_all(&root).unwrap();
    }

    /// The commands a kind's CI workflow runs after setting up its tools, in order. The
    /// pinned Hedgewitch Action's step is the command it runs, `hedgewitch tend`.
    fn ci_checks(files: &BTreeMap<String, String>) -> Vec<String> {
        let workflow = &files[".github/workflows/ci.yml"];
        // With a test list, AGENTS.md pipes the listing command to tend, as the Action reads it.
        let tend = listing(workflow).map_or_else(
            || TEND.to_string(),
            |list| format!("{list} | {TEND} --tests -"),
        );
        workflow
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.starts_with(HEDGEWITCH_ACTION) {
                    return Some(tend.clone());
                }
                if line.starts_with(CARGO_DENY_ACTION) {
                    return Some(CARGO_DENY.to_string());
                }
                line.strip_prefix("- run: ").map(str::to_string)
            })
            .filter(|run| run != "rustup toolchain install")
            .filter(|run| run != "pnpm install --frozen-lockfile")
            .collect()
    }

    /// The step a kind's workflow lists its tests in, for the Action's `tests` input.
    const LIST_STEP: &str = "- name: List the tests, for anchored specs";
    /// Where that step writes the list.
    const LIST_FILE: &str = r#" > "$RUNNER_TEMP/tests.txt""#;
    /// The Action's input that reads it.
    const TESTS_INPUT: &str = "tests: ${{ runner.temp }}/tests.txt";

    /// The command a workflow lists its tests with, if it has a listing step.
    fn listing(workflow: &str) -> Option<String> {
        let mut lines = workflow.lines().map(str::trim);
        lines.find(|line| *line == LIST_STEP)?;
        let run = lines.next()?.strip_prefix("run: ")?;
        let command = run
            .strip_suffix(LIST_FILE)
            .unwrap_or_else(|| panic!("`{run}` doesn't write the test list to{LIST_FILE}"));
        Some(command.to_string())
    }

    /// How an audited Rust project's workflow names cargo-deny's Action, before its pinned SHA.
    const CARGO_DENY_ACTION: &str = "uses: EmbarkStudios/cargo-deny-action@";
    /// The command that Action runs, given `command-arguments: licenses`, as AGENTS.md lists it.
    const CARGO_DENY: &str = "cargo deny check licenses";

    /// How a workflow names Hedgewitch's Action, before its pinned SHA.
    const HEDGEWITCH_ACTION: &str = "uses: vixygrey/hedgewitch@";
    /// The command that Action runs, as AGENTS.md lists it.
    const TEND: &str = "hedgewitch tend";

    #[test]
    fn every_kind_with_checks_has_a_ci_workflow_that_runs_them() {
        for (kind, audited) in variants() {
            let files = render(kind, audited, &variables(&options(kind))).unwrap();
            let workflow = files
                .get(".github/workflows/ci.yml")
                .unwrap_or_else(|| panic!("{kind} has no CI workflow"));
            assert!(workflow.contains("group: ci-${{ github.ref }}\n"), "{kind}");
            let last = ci_checks(&files).pop().unwrap_or_default();
            assert!(
                last == TEND || last.ends_with(&format!("| {TEND} --tests -")),
                "{kind}: {last}"
            );
            // The Action reads a test list exactly when the workflow writes one, before it.
            let listed_at = workflow.find(LIST_STEP);
            assert_eq!(
                workflow.contains(TESTS_INPUT),
                listed_at.is_some(),
                "{kind}"
            );
            if let Some(at) = listed_at {
                assert!(at < workflow.find(HEDGEWITCH_ACTION).unwrap(), "{kind}");
            }
            assert!(
                workflow.contains("permissions:\n  contents: read\n"),
                "{kind}"
            );
            for line in workflow.lines().filter(|l| {
                l.trim_start().starts_with("uses:") || l.trim_start().starts_with("- uses:")
            }) {
                let action = line.split("uses:").nth(1).unwrap().trim();
                let (_, rest) = action
                    .split_once('@')
                    .unwrap_or_else(|| panic!("{kind}: {line}"));
                let sha = rest.split_whitespace().next().unwrap();
                assert!(
                    sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
                    "{kind}: {line} isn't pinned to a full commit SHA"
                );
                assert!(
                    rest.contains("# v"),
                    "{kind}: {line} doesn't name its version"
                );
            }
            // The workflow runs exactly the commands the kind's AGENTS.md lists.
            let agents = &files["AGENTS.md"];
            let block = agents
                .split("```sh\n")
                .nth(1)
                .unwrap()
                .split("```")
                .next()
                .unwrap();
            let listed: Vec<String> = block.lines().map(str::to_string).collect();
            assert_eq!(ci_checks(&files), listed, "{kind}");
        }
    }

    #[test]
    fn a_kind_lists_its_tests_exactly_when_its_test_runner_can() {
        for (kind, audited) in variants() {
            let files = render(kind, audited, &variables(&options(kind))).unwrap();
            // Rust's harness and Vitest list their tests; Node's runner can't.
            let can_list = files.contains_key("Cargo.toml")
                || files
                    .get("package.json")
                    .is_some_and(|package| package.contains("\"vitest\""));
            let lists = listing(&files[".github/workflows/ci.yml"]).is_some();
            assert_eq!(lists, can_list, "{kind}");
        }
    }

    #[test]
    fn quickenings_templates_workflow_runs_every_kinds_checks() {
        let workflow = include_str!("../.github/workflows/templates.yml");
        let mut tested = Vec::new();
        let mut lines = workflow.lines();
        while let Some(line) = lines.next() {
            let Some(kind) = line.trim().strip_prefix("- kind: ") else {
                continue;
            };
            let audited = match lines.next().unwrap().trim().strip_prefix("audited: ") {
                Some("true") => true,
                Some("false") => false,
                other => panic!("{kind}: `audited:` is {other:?}, not true or false"),
            };
            let checks = lines
                .next()
                .unwrap()
                .trim()
                .strip_prefix("checks: ")
                .unwrap()
                .trim_matches('"');
            let list = lines
                .next()
                .unwrap()
                .trim()
                .strip_prefix("list: ")
                .unwrap()
                .trim_matches('"');
            let files = render(kind, audited, &variables(&options(kind))).unwrap();
            // hedgewitch tend and cargo deny run through their Actions in steps of their own.
            let commands: Vec<String> = ci_checks(&files)
                .into_iter()
                .filter(|command| !command.contains(TEND) && command != CARGO_DENY)
                .collect();
            assert_eq!(checks, commands.join(" && "), "{kind} {audited}");
            let listed = listing(&files[".github/workflows/ci.yml"]).unwrap_or_default();
            assert_eq!(list, listed, "{kind} {audited}");
            // A licence check in the kind's workflow is run here at the same pin.
            let workflow_file = &files[".github/workflows/ci.yml"];
            if let Some(deny) = workflow_file
                .lines()
                .map(str::trim)
                .find(|line| line.starts_with(CARGO_DENY_ACTION))
            {
                assert!(
                    workflow.lines().any(|line| line.trim() == deny),
                    "templates.yml doesn't run {deny}"
                );
            }
            tested.push((kind, audited));
        }
        tested.sort_unstable();
        let mut expected: Vec<(&str, bool)> = variants().collect();
        expected.sort_unstable();
        assert_eq!(
            tested, expected,
            "every kind is tested, with and without --audited"
        );
        // Every generated project is checked by the same Hedgewitch release its workflow pins.
        let pin = render("base", false, &variables(&options("base"))).unwrap()[".github/workflows/ci.yml"]
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with(HEDGEWITCH_ACTION))
            .unwrap()
            .to_string();
        assert!(
            workflow.lines().any(|line| line.trim() == pin),
            "templates.yml doesn't run {pin}"
        );
    }

    #[test]
    fn prettier_leaves_the_markdown_lint_configuration_parseable_by_rumdl() {
        // Prettier writes a trailing comma in a .jsonc file, which rumdl can't parse:
        // it then ignores the file without saying so (Muniment's linting-and-formatting.md). Every kind that runs
        // Prettier on the whole project turns trailing commas off for that file.
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            if !files.contains_key("package.json") {
                continue;
            }
            let prettier = files
                .get(".prettierrc.json")
                .unwrap_or_else(|| panic!("{kind}: no .prettierrc.json"));
            assert!(
                prettier.contains(r#""files": ".markdownlint.jsonc""#)
                    && prettier.contains(r#""trailingComma": "none""#),
                "{kind}: .prettierrc.json doesn't keep .markdownlint.jsonc free of trailing commas"
            );
            assert!(!files[".markdownlint.jsonc"].contains(",\n}"), "{kind}");
        }
    }

    #[test]
    fn dependabot_groups_minor_and_patch_updates_except_rust_releases() {
        // Muniment's dependency-updates record: each entry but rust-toolchain groups its
        // minor and patch updates, so each merge leaves fewer pull requests needing a rebase.
        let mut configs: Vec<(String, String)> = KINDS
            .iter()
            .filter_map(|(kind, _)| {
                let files = render(kind, false, &variables(&options(kind))).unwrap();
                files
                    .get(".github/dependabot.yml")
                    .map(|config| (kind.to_string(), config.clone()))
            })
            .collect();
        configs.push((
            "quickening".into(),
            include_str!("../.github/dependabot.yml").into(),
        ));
        let group = "    groups:\n      minor-and-patch:\n        update-types: [minor, patch]\n";
        for (name, config) in configs {
            let entries: Vec<&str> = config.split("  - package-ecosystem: ").skip(1).collect();
            assert!(!entries.is_empty(), "{name}: no entries");
            for entry in entries {
                let ecosystem = entry.lines().next().unwrap();
                assert!(
                    entry.contains("    schedule:\n      interval: weekly\n"),
                    "{name} {ecosystem}: not weekly"
                );
                assert!(!entry.contains("dependency-type"), "{name} {ecosystem}");
                if ecosystem == "rust-toolchain" {
                    assert!(
                        !entry.contains("groups:"),
                        "{name}: Rust releases arrive alone"
                    );
                } else {
                    assert!(
                        entry.contains(group),
                        "{name} {ecosystem}: no minor-and-patch group"
                    );
                }
            }
        }
    }

    #[test]
    fn pnpm_refuses_versions_younger_than_dependabots_cooldown() {
        // A version Dependabot would still be waiting on must not install either, so a
        // template pinned by hand to a too-young release fails templates.yml (docs/decisions/template-checks.md).
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            if !files.contains_key("package.json") {
                continue;
            }
            let workspace = files
                .get("pnpm-workspace.yaml")
                .unwrap_or_else(|| panic!("{kind}: no pnpm-workspace.yaml"));
            let minutes: u32 = workspace
                .lines()
                .find_map(|line| line.trim().strip_prefix("minimumReleaseAge: "))
                .unwrap_or_else(|| panic!("{kind}: no minimumReleaseAge"))
                .parse()
                .unwrap_or_else(|e| panic!("{kind}: minimumReleaseAge: {e}"));
            let dependabot = &files[".github/dependabot.yml"];
            let days: Vec<u32> = dependabot
                .lines()
                .filter_map(|line| line.trim().strip_prefix("default-days: "))
                .map(|d| d.parse().unwrap())
                .collect();
            assert!(!days.is_empty(), "{kind}: no Dependabot cooldown");
            for day in days {
                assert_eq!(
                    minutes,
                    day * 24 * 60,
                    "{kind}: pnpm's minimum and Dependabot's cooldown"
                );
            }
        }
    }

    #[test]
    fn quickenings_markdown_job_installs_the_rumdl_release_its_action_names() {
        // Dependabot moves the action's SHA and version comment, never the `version`
        // input, so the two must match or the job lints with an older rumdl (docs/decisions/template-checks.md).
        let workflow = include_str!("../.github/workflows/templates.yml");
        let action = workflow
            .lines()
            .find_map(|line| line.trim().strip_prefix("uses: rvben/rumdl@"))
            .expect("templates.yml installs rumdl with its action");
        let (sha, tag) = action
            .split_once(" # v")
            .expect("the action names its version");
        assert!(
            sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "{sha}"
        );
        let version = workflow
            .lines()
            .find_map(|line| line.trim().strip_prefix("version: "))
            .expect("the rumdl action is given a version");
        assert_eq!(
            version,
            format!("\"{tag}\""),
            "rumdl's version and its action's tag"
        );
    }

    #[test]
    fn output_tells_a_closed_reader_from_a_real_failure() {
        /// A writer that fails every write with `kind`.
        struct Failing(io::ErrorKind);
        impl Write for Failing {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::new(self.0, "refused"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut buffer = Vec::new();
        write_output(&mut buffer, "hello\n").unwrap();
        assert_eq!(buffer, b"hello\n");

        let closed = write_output(&mut Failing(io::ErrorKind::BrokenPipe), "x");
        assert!(matches!(closed, Err(Error::OutputClosed)), "{closed:?}");

        let full = write_output(&mut Failing(io::ErrorKind::StorageFull), "x").unwrap_err();
        assert!(matches!(full, Error::Output(_)), "{full:?}");
        assert!(
            full.to_string()
                .contains("Could not print to standard output")
        );
    }

    #[test]
    fn web_checks_run_stylelint_on_the_css() {
        let files = render("web", false, &variables(&options("web"))).unwrap();
        assert!(files["package.json"].contains("stylelint \\\"site/**/*.css\\\""));
        assert!(files[".stylelintrc.json"].contains("stylelint-config-standard"));
        assert!(files["AGENTS.md"].contains("the CSS with stylelint"));
    }

    #[test]
    fn commit_types_include_sec() {
        let files = render("base", false, &variables(&options("base"))).unwrap();
        let types = files["CONTRIBUTING.md"]
            .lines()
            .find(|line| line.starts_with("- **Types:**"))
            .unwrap();
        for kind in ["`feat`", "`fix`", "`perf`", "`revert`", "`sec`"] {
            assert!(types.contains(kind), "{types}");
        }
        let own = include_str!("../CONTRIBUTING.md");
        assert!(
            own.lines().any(|line| line == types),
            "Quickening's own CONTRIBUTING.md lists the same types"
        );
    }

    #[test]
    fn every_kind_scans_for_secrets_at_commit_and_push() {
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            let config = &files[".pre-commit-config.yaml"];
            let rev = config
                .lines()
                .find_map(|line| line.trim().strip_prefix("rev: "))
                .unwrap_or_else(|| panic!("{kind}: no rev"));
            let (sha, comment) = rev.split_once(' ').unwrap();
            assert!(
                sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
                "{kind}: {rev}"
            );
            assert!(
                comment.starts_with("# frozen: v"),
                "{kind}: Dependabot reads `# frozen:`"
            );
            assert!(config.contains("stages: [pre-commit]"), "{kind}");
            assert!(config.contains("stages: [pre-push]"), "{kind}");
            // The push hook scans a range of commits, so it must run even when the range
            // changes no file: a secret added and then removed leaves none (Muniment's secret-scanning.md).
            let push_hook = config
                .split("- id: gitleaks")
                .find(|hook| hook.contains("stages: [pre-push]"))
                .unwrap_or_else(|| panic!("{kind}: no push-stage gitleaks hook"));
            assert!(push_hook.contains("always_run: true"), "{kind}");
            assert!(push_hook.contains("pass_filenames: false"), "{kind}");
            assert!(
                config.contains("--log-opts=\"$PRE_COMMIT_FROM_REF..$PRE_COMMIT_TO_REF\""),
                "{kind}"
            );
            let ecosystems = &files[".github/dependabot.yml"];
            assert!(
                ecosystems.contains("- package-ecosystem: pre-commit\n"),
                "{kind}"
            );
            assert!(
                files["CONTRIBUTING.md"]
                    .contains("pre-commit install --hook-type pre-commit --hook-type pre-push"),
                "{kind}"
            );
        }
    }

    #[test]
    fn every_kind_uses_git_alone() {
        // git is the only version control tool (Muniment's version-control.md).
        for (kind, _) in KINDS {
            for (path, content) in render(kind, false, &variables(&options(kind))).unwrap() {
                let content = content.to_lowercase();
                let names_jj = content
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| word == "jj" || word == "jujutsu");
                assert!(!names_jj, "{kind}: {path} mentions Jujutsu");
            }
        }
    }

    #[test]
    fn decisions_are_topic_files_that_link_to_muniment() {
        // Records are topic files, rewritten in place, in Muniment's format, and the estate's
        // own records live only in Muniment (Muniment's decision-records.md).
        let muniment = "https://github.com/vixygrey/muniment/blob/main/docs/decisions/";
        for (kind, _) in KINDS {
            let files = render(kind, false, &variables(&options(kind))).unwrap();
            let index = &files["docs/decisions/README.md"];
            assert!(
                index.contains(&format!("{muniment}decision-records.md")),
                "{kind}"
            );
            // The topic table is Hedgewitch's to write, exactly as `hedgewitch tend --index`
            // writes it for a repository with no records, so a new project passes `tend`.
            assert!(
                index.ends_with(
                    "<!-- tend:topics -->\n\nNo decision records yet.\n\n<!-- /tend:topics -->\n"
                ),
                "{kind}"
            );
            assert!(files["AGENTS.md"].contains("rewritten in place"), "{kind}");
            assert!(
                files["docs/specs/_template.md"].contains(&format!("{muniment}specs.md")),
                "{kind}"
            );
            for (path, content) in &files {
                assert!(
                    !content.contains("ADR-"),
                    "{kind}: {path} cites a numbered ADR"
                );
            }
        }
    }

    #[test]
    fn writes_into_a_new_directory_and_refuses_a_full_one() {
        let root = std::env::temp_dir().join(format!("quickening-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let vars = variables(&options("base"));
        let files = render("base", false, &vars).unwrap();
        write_files(&root, &files).unwrap();
        assert!(root.join(".assets/BRAND.md").is_file());
        assert!(matches!(
            write_files(&root, &files),
            Err(Error::NotEmpty(_))
        ));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn audited_parses_as_a_flag() {
        let Ok(Cli::New(plain)) = parse(&args(&["new", "sample"])) else {
            panic!("`new sample` should parse");
        };
        assert!(!plain.audited);
        let Ok(Cli::New(audited)) = parse(&args(&["new", "sample", "--audited", "--kind", "rust"]))
        else {
            panic!("--audited should parse");
        };
        assert!(audited.audited);
        assert_eq!(audited.kind, "rust");
        assert!(usage().contains("--audited"));
    }

    #[test]
    fn audited_projects_get_the_profiles_drafts() {
        for (kind, _) in KINDS {
            let vars = variables(&options(kind));
            let plain = render(kind, false, &vars).unwrap();
            let audited = render(kind, true, &vars).unwrap();
            for draft in AUDITED_DRAFTS {
                assert!(!plain.contains_key(draft), "{kind}: {draft}");
                assert!(
                    audited[draft].contains("(to be written"),
                    "{kind}: {draft} leaves nothing for a person to write"
                );
            }
            // The profile starts only once a person accepts the record (Muniment's audited-profile.md).
            assert!(
                audited["docs/decisions/audited.md"].starts_with("---\nstatus: proposed\n"),
                "{kind}"
            );
            // Its row is in the table tend generates, so the index isn't out of date.
            assert!(
                audited["docs/decisions/README.md"].contains("\n| [Audited](audited.md) |"),
                "{kind}"
            );
        }
    }

    /// `text` without the lines from the one starting `first` up to, not including, the
    /// next line starting `until`.
    fn without_lines(text: &str, first: &str, until: &str) -> String {
        let mut out = String::new();
        let mut skipping = false;
        for line in text.split_inclusive('\n') {
            if line.starts_with(first) {
                skipping = true;
            } else if skipping && line.starts_with(until) {
                skipping = false;
            }
            if !skipping {
                out.push_str(line);
            }
        }
        out
    }

    #[test]
    fn the_audited_profile_only_adds_to_what_every_project_gets() {
        for (kind, _) in KINDS {
            let vars = variables(&options(kind));
            let plain = render(kind, false, &vars).unwrap();
            let audited = render(kind, true, &vars).unwrap();
            let rust = *kind == "rust";

            let mut added: Vec<&str> = AUDITED_DRAFTS.to_vec();
            if rust {
                added.extend([".config/nextest.toml", "deny.toml"]);
            }
            added.sort_unstable();
            let new: Vec<&str> = audited
                .keys()
                .map(String::as_str)
                .filter(|path| !plain.contains_key(*path))
                .collect();
            assert_eq!(new, added, "{kind}");

            let mut expected = vec![
                ".github/ISSUE_TEMPLATE/grievance.yml",
                ".github/pull_request_template.md",
                "docs/decisions/README.md",
            ];
            if rust {
                expected.extend([
                    ".github/workflows/ci.yml",
                    ".github/workflows/release.yml",
                    "AGENTS.md",
                    "Cargo.toml",
                ]);
            }
            expected.sort_unstable();
            let changed: Vec<&str> = plain
                .keys()
                .map(String::as_str)
                .filter(|path| plain[*path] != audited[*path])
                .collect();
            assert_eq!(changed, expected, "{kind}");

            // `## AI assistance` comes right after `## Verification`, and is all that's added
            // (Muniment's authorship-and-review.md).
            let template = &audited[".github/pull_request_template.md"];
            let after = template.split_once("\n## Verification\n").unwrap().1;
            let next = after.lines().find(|line| line.starts_with("## ")).unwrap();
            assert_eq!(next, "## AI assistance", "{kind}");
            assert_eq!(
                without_lines(template, "## AI assistance", "## "),
                plain[".github/pull_request_template.md"],
                "{kind}"
            );

            // An optional Requirements affected field, last (Muniment's defect-traceability.md).
            let grievance = &audited[".github/ISSUE_TEMPLATE/grievance.yml"];
            let field = grievance
                .strip_prefix(plain[".github/ISSUE_TEMPLATE/grievance.yml"].trim_end())
                .unwrap_or_else(|| panic!("{kind}: the grievance form changes before its end"));
            assert!(field.contains("label: Requirements affected\n"), "{kind}");
            assert!(!field.contains("required: true"), "{kind}");

            // The index gains the audited record's row and loses its "no records" line.
            let index: String = audited["docs/decisions/README.md"]
                .split_inclusive('\n')
                .filter(|line| !line.starts_with('|'))
                .collect();
            assert_eq!(
                index,
                plain["docs/decisions/README.md"].replace("No decision records yet.\n", ""),
                "{kind}"
            );

            if rust {
                assert!(audited["Cargo.toml"].contains("\npublish = false\n"));
                let manifest: String = audited["Cargo.toml"]
                    .split_inclusive('\n')
                    .filter(|line| !line.starts_with('#') && *line != "publish = false\n")
                    .collect();
                assert_eq!(manifest, plain["Cargo.toml"]);

                let agents: String = audited["AGENTS.md"]
                    .split_inclusive('\n')
                    .filter(|line| !line.contains("cargo deny") && !line.contains("cargo-deny"))
                    .collect::<String>()
                    .replace("Run all five", "Run all four");
                assert_eq!(agents, plain["AGENTS.md"]);

                let workflow = &audited[".github/workflows/ci.yml"];
                assert!(workflow.contains(&format!("        {CARGO_DENY_ACTION}")));
                assert!(workflow.contains("          command-arguments: licenses\n"));
                assert_eq!(
                    without_lines(
                        workflow,
                        "      - name: Check dependencies' licences",
                        "      - "
                    ),
                    plain[".github/workflows/ci.yml"]
                );

                // The release gains the evidence job, waits for it, and attests the SBOM.
                let release = &audited[".github/workflows/release.yml"];
                let without_evidence = without_lines(
                    &without_lines(release, "  # The release evidence", "  publish:"),
                    "      # Each archive's SBOM",
                    "      # The tag's message",
                )
                .replace("needs: [build, evidence]", "needs: [build]");
                assert_eq!(without_evidence, plain[".github/workflows/release.yml"]);
            }
        }
    }

    #[test]
    fn audited_rust_projects_allow_exactly_muniments_licences() {
        // Muniment's licence-policy.md, which deny.toml allows exactly, unused entries included.
        const ALLOWED: [&str; 11] = [
            "MIT",
            "Apache-2.0",
            "Apache-2.0 WITH LLVM-exception",
            "BSD-2-Clause",
            "BSD-3-Clause",
            "ISC",
            "Zlib",
            "Unicode-3.0",
            "MPL-2.0",
            "BlueOak-1.0.0",
            "CDLA-Permissive-2.0",
        ];
        let files = render("rust", true, &variables(&options("rust"))).unwrap();
        let deny = &files["deny.toml"];
        let list = deny
            .split_once("\nallow = [\n")
            .and_then(|(_, rest)| rest.split_once("\n]\n"))
            .unwrap()
            .0;
        let allowed: Vec<&str> = list
            .lines()
            .map(|line| line.trim().trim_end_matches(',').trim_matches('"'))
            .collect();
        assert_eq!(allowed, ALLOWED);
        assert!(deny.contains("\nunused-allowed-license = \"allow\"\n"));
        // The project's own crate is left out, which cargo-deny does only for unpublished ones.
        assert!(deny.contains("\n[licenses.private]\nignore = true\n"));
        assert!(files["Cargo.toml"].contains("\npublish = false\n"));
    }

    #[test]
    fn audited_projects_are_told_to_finish_their_drafts() {
        let mut options = options("rust");
        let plain = next_steps(&options);
        options.audited = true;
        let steps = next_steps(&options);
        assert_eq!(steps.len(), plain.len() + 2);
        assert!(
            steps
                .iter()
                .any(|step| AUDITED_DRAFTS.iter().all(|draft| step.contains(draft)))
        );
        assert!(
            steps
                .iter()
                .any(|step| step.contains(".github/workflows/release.yml"))
        );
        let mut typescript = self::options("typescript");
        typescript.audited = true;
        assert!(
            next_steps(&typescript)
                .iter()
                .any(|step| step.contains("writes no release workflow for this kind"))
        );
        assert!(
            creation_report(&options, Path::new("sample"), &[], &[]).contains("(rust, audited)")
        );
    }

    #[test]
    fn profile_layers_are_the_profile_or_the_profile_for_a_kind() {
        let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let kinds = layout::kinds(&real).unwrap();
        assert_eq!(
            layout::profile_layers(&real, &kinds).unwrap(),
            ["_profiles/audited", "_profiles/audited-rust"]
        );

        let root = std::env::temp_dir().join(format!("quickening-profiles-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for kind in ["base", "rust"] {
            fs::create_dir_all(root.join(kind)).unwrap();
            fs::write(root.join(kind).join(layout::KIND_FILE), kind).unwrap();
        }
        let profiles = root.join(layout::PROFILES_DIR);
        let kinds = layout::kinds(&root).unwrap();
        assert!(layout::profile_layers(&root, &kinds).unwrap().is_empty());

        fs::create_dir_all(profiles.join("audited")).unwrap();
        fs::create_dir_all(profiles.join("audited-rust")).unwrap();
        // The profiles folder is never offered as a kind.
        let kinds = layout::kinds(&root).unwrap();
        let names: Vec<&str> = kinds.iter().map(|kind| kind.name.as_str()).collect();
        assert_eq!(names, ["base", "rust"]);
        assert_eq!(
            layout::profile_layers(&root, &kinds).unwrap(),
            ["_profiles/audited", "_profiles/audited-rust"]
        );

        for name in ["audited-go", "Strict", "strict", "audited-"] {
            fs::create_dir_all(profiles.join(name)).unwrap();
            let error = layout::profile_layers(&root, &kinds).unwrap_err();
            assert!(
                error.contains("can't be a profile layer"),
                "{name}: {error}"
            );
            fs::remove_dir_all(profiles.join(name)).unwrap();
        }
        fs::write(profiles.join("stray.md"), "").unwrap();
        assert!(
            layout::profile_layers(&root, &kinds)
                .unwrap_err()
                .contains("can't be a profile layer")
        );
        fs::remove_file(profiles.join("stray.md")).unwrap();
        fs::write(profiles.join("audited").join(layout::KIND_FILE), "x").unwrap();
        assert!(
            layout::profile_layers(&root, &kinds)
                .unwrap_err()
                .contains("is not a kind")
        );
        fs::remove_dir_all(&root).unwrap();
    }

    /// A generated workflow's job, from its `  <name>:` line to the next job or the end.
    fn job<'a>(workflow: &'a str, name: &str) -> &'a str {
        let start = workflow
            .find(&format!("\n  {name}:\n"))
            .unwrap_or_else(|| panic!("no {name} job"));
        let rest = &workflow[start + 1..];
        let end = rest[1..]
            .match_indices("\n  ")
            .find(|(at, _)| {
                let line = &rest[at + 4..];
                !line.starts_with(' ') && !line.starts_with('#')
            })
            .map_or(rest.len(), |(at, _)| at + 1);
        &rest[..end]
    }

    #[test]
    fn rust_projects_release_from_a_signed_tag() {
        for (kind, audited) in variants() {
            let files = render(kind, audited, &variables(&options(kind))).unwrap();
            let Some(release) = files.get(".github/workflows/release.yml") else {
                assert_ne!(kind, "rust");
                continue;
            };
            assert_eq!(kind, "rust", "only Rust projects release binaries");
            // Pull requests build; only a tag publishes (docs/decisions/rust-releases.md).
            assert!(release.contains("on:\n  pull_request:\n  push:\n    tags: [\"v*\"]\n"));
            assert!(release.contains("permissions:\n  contents: read\n"));
            let publish = job(release, "publish");
            assert!(publish.contains("    if: startsWith(github.ref, 'refs/tags/v')\n"));
            for check in [
                "is a lightweight tag",
                ".verification.verified",
                "git merge-base --is-ancestor \"$GITHUB_SHA\" origin/main",
                "doesn't match Cargo.toml's version",
            ] {
                assert!(publish.contains(check), "{check}");
            }
            assert!(publish.contains("uses: actions/attest-build-provenance@"));
            assert!(publish.contains("subject-checksums: dist/SHA256SUMS\n"));
            // The tag's message is the notes, unchanged (Muniment's releases.md).
            assert!(publish.contains("--notes-from-tag dist/*\n"));
            for target in ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"] {
                assert!(job(release, "build").contains(&format!("- target: {target}\n")));
            }

            if audited {
                // The assets and attestations Hedgewitch's walk looks for (Muniment's
                // release-evidence.md): junit*.xml, tend.txt, matrix.md, *.cdx.json, and an SBOM
                // attestation for each archive, as well as SHA256SUMS and provenance.
                let evidence = job(release, "evidence");
                for asset in [
                    "evidence/junit.xml",
                    "evidence/tend.txt",
                    "evidence/matrix.md",
                    "sample.cdx.json evidence/",
                ] {
                    assert!(evidence.contains(asset), "{asset}");
                }
                assert!(publish.contains("needs: [build, evidence]\n"));
                assert!(publish.contains("uses: actions/attest@"));
                assert!(publish.contains("sbom-path: dist/sample.cdx.json\n"));
                assert!(
                    files[".config/nextest.toml"]
                        .contains("[profile.ci.junit]\npath = \"junit.xml\"\n")
                );
                // The same Hedgewitch release checks the project in CI and for its evidence.
                let pin = |workflow: &str| {
                    workflow
                        .lines()
                        .map(str::trim)
                        .find(|line| line.starts_with(HEDGEWITCH_ACTION))
                        .unwrap()
                        .to_string()
                };
                assert_eq!(pin(evidence), pin(&files[".github/workflows/ci.yml"]));
            } else {
                assert!(!release.contains("\n  evidence:\n"));
                assert!(publish.contains("needs: [build]\n"));
            }
        }
    }

    #[test]
    fn every_generated_workflow_pins_its_actions() {
        for (kind, audited) in variants() {
            let files = render(kind, audited, &variables(&options(kind))).unwrap();
            for (path, workflow) in files
                .iter()
                .filter(|(path, _)| path.starts_with(".github/workflows/"))
            {
                for line in workflow
                    .lines()
                    .map(str::trim_start)
                    .filter(|line| line.starts_with("uses:") || line.starts_with("- uses:"))
                {
                    let action = line.split("uses:").nth(1).unwrap().trim();
                    let (_, rest) = action
                        .split_once('@')
                        .unwrap_or_else(|| panic!("{kind} {audited} {path}: {line}"));
                    let sha = rest.split_whitespace().next().unwrap();
                    assert!(
                        sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
                        "{kind} {audited} {path}: {line} isn't pinned to a full commit SHA"
                    );
                    assert!(
                        rest.contains("# v"),
                        "{kind} {audited} {path}: {line} doesn't name its version"
                    );
                }
            }
        }
    }
}
