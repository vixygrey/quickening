//! Quickening scaffolds new projects for the estate.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

mod land;
#[cfg(test)]
mod layout;

// `RUST_TOOLCHAIN` and `RUST_VERSION`: the Rust release Quickening pins, such as `1.100.1`,
// and its major and minor, such as `1.100`; a new Rust project starts on them (ADR-0006).
// `KINDS`: every kind, from the folders in `templates/`, as (name, summary), `base` first.
// `KIND_LAYERS`: each kind's template folders in the order they are layered, such as
// `["base", "_layers/node", "typescript"]` (ADR-0011).
// `TEMPLATES`: every template file, as (path under `templates/`, contents).
include!(concat!(env!("OUT_DIR"), "/templates.rs"));

const DEFAULT_OWNER: &str = "vixygrey";
/// Where Landing, the reusable workflow every room's `land.yml` calls, is published
/// (ADR-0020).
const QUICKENING_REMOTE: &str = "https://github.com/vixygrey/quickening";
/// What `land.yml` names in place of a commit when the release's tag can't be read.
const UNPINNED: &str = "not-pinned";
const UNDECIDED: &str = "_to be decided_";

const USAGE: &str = "\
Scaffold a new project with AGENTS.md, a brand guide, decision records,
issue and pull request templates, and editor and git configuration.

Usage:
  quickening new <name> [options]
  quickening kinds
  quickening land-check <pull request>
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
                         the project is a colocated jj and git repository, or a
                         git repository when jj isn't installed

`land-check` decides whether a pull request may land on the repository's default
branch, for the Land workflow, and prints the commit to push (ADR-0020). It reads
GitHub through `gh`, for the repository in GH_REPO or the current directory.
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
        command: &'static str,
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
    ClockBeforeEpoch {
        seconds: u64,
    },
    Land(land::Error),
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
            Error::Land(error) => write!(f, "{error}"),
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
            Error::RepoInit {
                path,
                command,
                detail,
            } => write!(
                f,
                "The files were written to {}, but `{command}` failed: {detail}\n\
                 Run `{command}` there yourself, or pass --no-vcs next time.",
                path.display()
            ),
            Error::Unfilled { file, marker } => write!(
                f,
                "Template {file} contains {marker}, which nothing fills, so nothing was written.\n\
                 This is a bug in Quickening's templates; please report it. \
                 (A template writes `{{{{{{{{` for a literal `{{{{`.)"
            ),
            Error::ClockBeforeEpoch { seconds } => write!(
                f,
                "The system clock is set {seconds} seconds before 1970-01-01, so today's date \
                 for ADR-0001 can't be worked out, and nothing was written.\n\
                 Set the system clock to the right date, then run the command again."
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
                    write!(f, ", followed by {INIT_STEPS}")?;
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
    LandCheck(u64),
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
        "land-check" => return parse_land_check(&args[1..]),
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

/// The arguments after `land-check`: one pull request number.
fn parse_land_check(args: &[String]) -> Result<Cli, Error> {
    match args {
        [flag] if flag == "-h" || flag == "--help" => Ok(Cli::Help),
        [number] => number
            .parse::<u64>()
            .ok()
            .filter(|number| *number > 0)
            .map(Cli::LandCheck)
            .ok_or_else(|| {
                Error::Usage(format!(
                    "`land-check` needs a pull request number, but got `{number}`."
                ))
            }),
        [] => Err(Error::Usage(
            "`land-check` needs a pull request number.".into(),
        )),
        [_, extra, ..] => Err(Error::Usage(format!(
            "Unexpected extra argument `{extra}`; `land-check` takes one pull request number."
        ))),
    }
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

/// The date at `now` as YYYY-MM-DD in UTC.
///
/// The date is UTC, not local: the standard library can't read the local time zone, and a
/// time zone crate would be Quickening's first dependency. So a project created in the
/// evening west of UTC is dated the next day, as the ADR template's Date line says.
fn utc_date(now: std::time::SystemTime) -> Result<String, Error> {
    match now.duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => Ok(civil_date(elapsed.as_secs() / 86_400)),
        Err(before) => Err(Error::ClockBeforeEpoch {
            seconds: before.duration().as_secs(),
        }),
    }
}

/// Converts days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm).
fn civil_date(days: u64) -> String {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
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
/// the kind's own layer on top (ADR-0005, ADR-0011).
///
/// Within a layer, `_fragments/<key>.md` fills `{{fragment:<key>}}`, a file ending in
/// `.append` is added to the end of the same file from an earlier layer, and any other
/// file is written as is (replacing an earlier layer's file of the same path).
/// Markers are then filled by [`fill`].
fn render(kind: &str, vars: &BTreeMap<&str, String>) -> Result<BTreeMap<String, String>, Error> {
    let layers = KIND_LAYERS
        .iter()
        .find(|(name, _)| *name == kind)
        .map_or(&[][..], |(_, layers)| *layers);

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
            out.push_str(&fill(fragment, &BTreeMap::new(), vars)?);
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

/// The template variables for `options`, written on `date`, with `land.yml` pinned to
/// `landing_commit`.
fn variables(
    options: &Options,
    date: &str,
    landing_commit: &str,
) -> BTreeMap<&'static str, String> {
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
            .map_or_else(|| UNDECIDED.to_string(), |room| format!("*{room}*")),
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
    vars.insert("date", date.to_string());
    vars.insert("landing_commit", landing_commit.to_string());
    vars.insert("quickening_version", env!("CARGO_PKG_VERSION").to_string());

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
const INIT_STEPS: &str = "`jj git init --colocate`, or `git init -b main` if jj isn't installed";

/// The kind of repository a new project got (ADR-0008).
#[derive(Debug, PartialEq)]
enum Repository {
    /// jj and git side by side: `.jj/` and `.git/`.
    Colocated,
    /// git alone, because jj isn't installed.
    Git,
}

/// Creates the project's repository: colocated jj and git when `jj` runs, and git alone
/// only when jj isn't installed. If jj is installed but fails, that is an error; falling
/// back to git then would hide the failure.
///
/// `jj` is the program to run as jj, so tests can stand in for it.
fn init_repository(root: &Path, jj: &str) -> Result<Repository, Error> {
    let run = |program: &str, args: &[&str], command: &'static str| {
        let failure = |detail: String| Error::RepoInit {
            path: root.to_path_buf(),
            command,
            detail,
        };
        match Command::new(program).args(args).current_dir(root).output() {
            Ok(output) if output.status.success() => Ok(Some(())),
            Ok(output) => Err(failure(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            )),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(failure(e.to_string())),
        }
    };
    if run(jj, &["git", "init", "--colocate"], "jj git init --colocate")?.is_some() {
        return Ok(Repository::Colocated);
    }
    match run(
        "git",
        &["init", "--quiet", "--initial-branch=main"],
        "git init -b main",
    )? {
        Some(()) => Ok(Repository::Git),
        None => Err(Error::RepoInit {
            path: root.to_path_buf(),
            command: "git init -b main",
            detail: "neither jj nor git is installed or on PATH.".into(),
        }),
    }
}

/// Writes `Cargo.lock` for a new Rust project, so its `--locked` checks pass (ADR-0007).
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
/// The tag of this Quickening's release, which every room's `land.yml` pins (ADR-0020).
fn release_tag() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}

/// The commit this Quickening's release tag names, read with `git ls-remote`, so
/// `land.yml` can pin Landing to it (ADR-0020). An error says why it couldn't be read.
fn landing_commit() -> Result<String, String> {
    let tag = release_tag();
    let output = Command::new("git")
        .args(["ls-remote", QUICKENING_REMOTE])
        .arg(format!("refs/tags/{tag}"))
        .arg(format!("refs/tags/{tag}^{{}}"))
        .output()
        .map_err(|e| format!("couldn't run git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    tagged_commit(&String::from_utf8_lossy(&output.stdout), &tag)
        .ok_or_else(|| format!("{QUICKENING_REMOTE} has no tag {tag}"))
}

/// The commit `tag` names in `git ls-remote` output: the commit an annotated tag points
/// to (its `^{}` line), or a lightweight tag's own.
fn tagged_commit(ls_remote: &str, tag: &str) -> Option<String> {
    let lines: Vec<(&str, &str)> = ls_remote
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .collect();
    let find = |name: &str| {
        lines
            .iter()
            .find(|(_, reference)| *reference == name)
            .map(|(commit, _)| *commit)
    };
    find(&format!("refs/tags/{tag}^{{}}"))
        .or_else(|| find(&format!("refs/tags/{tag}")))
        .filter(|commit| commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit()))
        .map(str::to_string)
}

/// Whether `kind` writes a CI workflow (ADR-0012).
fn has_ci(kind: &str) -> bool {
    KIND_LAYERS
        .iter()
        .filter(|(name, _)| *name == kind)
        .flat_map(|(_, layers)| layers.iter())
        .any(|layer| {
            let path = format!("{layer}/dot-github/workflows/ci.yml");
            TEMPLATES.iter().any(|(template, _)| *template == path)
        })
}

/// What to do once the project is written. `unpinned` is why `land.yml` couldn't be
/// pinned, when it couldn't.
fn next_steps(
    options: &Options,
    repository: Option<&Repository>,
    unpinned: Option<&str>,
) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if repository == Some(&Repository::Git) {
        notes.push(
            "jj isn't installed, so this is a git repository. To use jj, install it and run \
             `jj git init --colocate` in the project."
                .into(),
        );
    }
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
    if let Some(reason) = unpinned {
        let tag = release_tag();
        notes.push(format!(
            "Pin .github/workflows/land.yml to Quickening {tag}, which couldn't be read \
             ({reason}): run `git ls-remote {QUICKENING_REMOTE} 'refs/tags/{tag}^{{}}' \
             refs/tags/{tag}`, and put the commit it prints (the `^{{}}` line's, when \
             there is one) in place of `{UNPINNED}` in its `uses:` line. Until then GitHub \
             rejects the workflow when it is started."
        ));
    }
    let owner = &options.owner;
    let repo = options.repo.as_deref().unwrap_or(&options.name);
    notes.push(format!(
        "Create the repository on GitHub, which adds it as the `origin` remote: \
         `gh repo create {owner}/{repo} --private --source .` (or `--public`)."
    ));
    notes.push(
        "Commit the files and push `main`: with jj, `jj commit -m \"<message>\"`, \
         `jj bookmark create main -r @-`, and `jj push --bookmark main`, the estate's \
         alias that scans for secrets first; with git, install the hooks once with \
         `pre-commit install --hook-type pre-commit --hook-type pre-push`, then commit and \
         `git push -u origin main`."
            .into(),
    );
    notes.push(format!(
        "Turn on private vulnerability reporting, which the issue forms' security link \
         needs: `gh api -X PUT repos/{owner}/{repo}/private-vulnerability-reporting`."
    ));
    notes.push(
        "Set up landing (ADR-0020 in Quickening): add an environment named `land` \
         (Settings, then Environments) that allows deployments only from `main`, with you \
         as its required reviewer. Make a key for it with `ssh-keygen -t ed25519 -N '' -C land \
         -f land`, add `land.pub` as a deploy key with write access (Settings, then Deploy \
         keys) and the contents of `land` as the environment's `LAND_DEPLOY_KEY` secret, \
         then delete both files."
            .into(),
    );
    let requirements = if has_ci(&options.kind) {
        "pull requests, signed commits, linear history, and the CI workflow's `Checks` job \
         (GitHub offers a check only after it has run once)"
    } else {
        "pull requests, signed commits, and linear history"
    };
    notes.push(format!(
        "Protect `main` with a ruleset (Settings, then Rules) that requires {requirements}, \
         with the deploy key as its only bypass actor. Land each pull request with `gh workflow run land.yml --ref main -f \
         pull-request=<number>`, never the merge button, which can't keep commits signed."
    ));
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
fn creation_report(
    options: &Options,
    root: &Path,
    written: &[&str],
    repository: Option<&Repository>,
    notes: &[String],
) -> String {
    let mut out = format!(
        "Created {} ({}) in {}, {} files.\n",
        options.name,
        options.kind,
        root.display(),
        written.len()
    );
    for file in written {
        out.push_str(&format!("  {file}\n"));
    }
    match repository {
        Some(Repository::Colocated) => out.push_str("It is a colocated jj and git repository.\n"),
        Some(Repository::Git) => out.push_str("It is a git repository.\n"),
        None => {}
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
    let landing = landing_commit();
    let vars = variables(
        options,
        &utc_date(std::time::SystemTime::now())?,
        landing.as_deref().unwrap_or(UNPINNED),
    );
    let files = render(&options.kind, &vars)?;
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
    let repository = if options.vcs {
        Some(init_repository(&root, "jj")?)
    } else {
        None
    };

    let notes = next_steps(
        options,
        repository.as_ref(),
        landing.as_ref().err().map(String::as_str),
    );
    Ok(creation_report(
        options,
        &root,
        &written,
        repository.as_ref(),
        &notes,
    ))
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
        Cli::LandCheck(number) => format!("{}\n", land::check(number).map_err(Error::Land)?),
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

    /// Variables for tests, with a fixed date so tests never depend on the clock.
    /// The commit tests pin `land.yml` to.
    const TEST_LANDING_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn test_vars(options: &Options) -> BTreeMap<&'static str, String> {
        variables(options, "2026-12-13", TEST_LANDING_COMMIT)
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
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
        for (kind, _) in KINDS {
            let vars = test_vars(&options(kind));
            render(kind, &vars).unwrap_or_else(|e| panic!("{kind}: {e}"));
        }
    }

    #[test]
    fn every_generated_markdown_file_passes_the_first_line_heading_rule() {
        // markdownlint and rumdl both turn MD041 on by default, so a room that lints its
        // Markdown fails on a file whose first content isn't a level 1 heading (#59).
        // Both skip HTML comments and blank lines before it, as this does. A file that
        // can't start with a heading turns the rule off in one of those comments.
        for (kind, _) in KINDS {
            let files = render(kind, &test_vars(&options(kind))).unwrap();
            let markdown: Vec<_> = files.iter().filter(|(p, _)| p.ends_with(".md")).collect();
            assert!(!markdown.is_empty(), "{kind}: no Markdown files");
            for (path, text) in markdown {
                let mut rest = text.trim_start();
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
        let vars = test_vars(&options("base"));
        let files = render("base", &vars).unwrap();
        for path in [
            "AGENTS.md",
            "CONTRIBUTING.md",
            ".assets/BRAND.md",
            "docs/decisions/README.md",
            "docs/decisions/0000-template.md",
            "docs/decisions/0001-record-decisions.md",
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
        let vars = test_vars(&options("base"));
        let files = render("base", &vars).unwrap();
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
        let files = render("rust", &test_vars(&options)).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let generated: Vec<_> = files
            .keys()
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
                // package.json (ADR-0010): what it writes for a Rust project, then one npm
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
            } else if path == ".github/workflows/land.yml" {
                // Quickening calls its own Landing, on main; every room calls a release.
                // From `name: Land` on, the two differ only in that line.
                let body = |text: &str| -> String {
                    let start = text
                        .find("name: Land\n")
                        .unwrap_or_else(|| panic!("{path} has no `name: Land`"));
                    text[start..]
                        .lines()
                        .map(|line| {
                            if line.trim_start().starts_with("uses: ") {
                                "    uses: <Landing>"
                            } else {
                                line
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                };
                assert!(own.contains("    uses: ./.github/workflows/landing.yml\n"));
                assert_eq!(
                    body(&own),
                    body(&files[path]),
                    "Quickening's own {path} differs from the template"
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
        let vars = test_vars(&options("rust"));
        let files = render("rust", &vars).unwrap();
        assert!(files[".gitignore"].contains(".env") && files[".gitignore"].contains("/target/"));
        assert!(files[".editorconfig"].contains("[*.rs]"));
        assert!(files["AGENTS.md"].contains("## Rust checks"));
        assert!(!files["AGENTS.md"].contains("Write the commands that run every check"));
        assert!(files.contains_key("Cargo.toml") && files.contains_key("src/main.rs"));

        let vars = test_vars(&options("typescript"));
        let files = render("typescript", &vars).unwrap();
        assert!(files[".gitignore"].contains("node_modules/"));
        assert!(
            !files[".gitignore"].contains("cdk"),
            "templates stay general: no one project's tooling"
        );
        assert!(files["AGENTS.md"].contains("## TypeScript checks"));
    }

    #[test]
    fn values_reach_the_brand_guide() {
        let vars = test_vars(&options("base"));
        let files = render("base", &vars).unwrap();
        assert!(files[".assets/BRAND.md"].contains("| **Room** | *the nursery* |"));
        assert!(files[".assets/BRAND.md"].contains("| **Hook** | _to be decided_ |"));
    }

    #[test]
    fn left_out_values_read_cleanly() {
        let Ok(Cli::New(options)) = parse(&args(&["new", "sample"])) else {
            panic!("`new sample` should parse");
        };
        let brand = &render("base", &test_vars(&options)).unwrap()[".assets/BRAND.md"];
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
    fn theme_rules_link_to_the_owners_master_guide() {
        let mut options = options("base");
        options.owner = "someone".into();
        let vars = test_vars(&options);
        let files = render("base", &vars).unwrap();
        let link = "https://github.com/someone/someone/blob/main/.assets/BRAND.md#theme-rules";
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
        assert_eq!(test_vars(&options("base"))["repo"], "sample");

        let Ok(Cli::New(options)) = parse(&args(&["new", "sample", "--repo", "sample-mcp"])) else {
            panic!("--repo sample-mcp should be accepted");
        };
        let vars = test_vars(&options);
        assert_eq!(vars["repo"], "sample-mcp");
        let files = render("base", &vars).unwrap();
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
                let files = render(kind, &test_vars(&options)).unwrap();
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
                    files["docs/decisions/0001-record-decisions.md"]
                        .starts_with(&format!("# ADR-0001: {display} records")),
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
        let files = render("typescript", &test_vars(&options("typescript"))).unwrap();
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
                ".github/workflows/land.yml",
                ".gitignore",
                ".markdownlint.jsonc",
                ".pre-commit-config.yaml",
                ".prettierignore",
                ".prettierrc.json",
                "AGENTS.md",
                "CONTRIBUTING.md",
                "README.md",
                "docs/decisions/0000-template.md",
                "docs/decisions/0001-record-decisions.md",
                "docs/decisions/README.md",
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
        let files = render("rust", &test_vars(&options("rust"))).unwrap();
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
            let files = render(kind, &test_vars(&options(kind))).unwrap();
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
        let files = render("rust", &test_vars(&options("rust"))).unwrap();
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
            message.contains("rustup toolchain install") && message.contains(INIT_STEPS),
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
    fn land_check_takes_one_positive_pull_request_number() {
        assert_eq!(
            parse(&args(&["land-check", "108"])).ok(),
            Some(Cli::LandCheck(108))
        );
        for list in [&["land-check", "-h"][..], &["land-check", "--help"]] {
            assert_eq!(parse(&args(list)).ok(), Some(Cli::Help), "{list:?}");
        }
        for list in [
            &["land-check"][..],
            &["land-check", "0"],
            &["land-check", "-1"],
            &["land-check", "1.5"],
            &["land-check", "#108"],
            &["land-check", ""],
            &["land-check", "108", "109"],
        ] {
            assert!(
                matches!(parse(&args(list)), Err(Error::Usage(_))),
                "{list:?}"
            );
        }
    }

    #[test]
    fn dates_are_utc_and_a_clock_before_1970_is_refused() {
        use std::time::{Duration, UNIX_EPOCH};
        let at = |seconds: u64| UNIX_EPOCH + Duration::from_secs(seconds);
        assert_eq!(utc_date(UNIX_EPOCH).unwrap(), "1970-01-01");
        // 2026-12-13 23:59:59 UTC is still the 13th; one second later is the 14th.
        assert_eq!(
            utc_date(at(20_800 * 86_400 + 86_399)).unwrap(),
            "2026-12-13"
        );
        assert_eq!(utc_date(at(20_801 * 86_400)).unwrap(), "2026-12-14");

        let error = utc_date(UNIX_EPOCH - Duration::from_secs(90)).unwrap_err();
        assert!(
            matches!(error, Error::ClockBeforeEpoch { seconds: 90 }),
            "{error:?}"
        );
        assert!(error.to_string().contains("Set the system clock"));

        let files = render("base", &test_vars(&options("base"))).unwrap();
        assert!(
            files["docs/decisions/0001-record-decisions.md"].contains("**Date:** 2026-12-13\n")
        );
    }

    #[test]
    fn the_repository_falls_back_to_git_only_when_jj_is_missing() {
        let root = std::env::temp_dir().join(format!("quickening-repo-{}", std::process::id()));
        let fresh = || {
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
        };

        fresh();
        let missing_jj = "quickening-test-no-such-program";
        assert_eq!(init_repository(&root, missing_jj).unwrap(), Repository::Git);
        assert!(root.join(".git").is_dir() && !root.join(".jj").exists());

        // `false` stands in for a jj that is installed but fails: no fallback to git.
        fresh();
        let error = init_repository(&root, "false").unwrap_err();
        assert!(
            matches!(
                error,
                Error::RepoInit {
                    command: "jj git init --colocate",
                    ..
                }
            ),
            "{error:?}"
        );
        assert!(!root.join(".git").exists());
        assert!(error.to_string().contains("--no-vcs"));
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
            let files = render(kind, &test_vars(&options(kind))).unwrap();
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

        let files = render("rust", &test_vars(&options("rust"))).unwrap();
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
            render("base", &test_vars(&options)).unwrap()["README.md"].clone()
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

    #[test]
    fn typescript_projects_use_pnpm_mise_and_pinned_tools() {
        let files = render("typescript", &test_vars(&options("typescript"))).unwrap();
        let package = &files["package.json"];
        for pin in [
            "\"@types/node\": \"26.6.11\"",
            "\"typescript\": \"6.0.3\"",
            "\"eslint\": \"10.16.0\"",
            "\"typescript-eslint\": \"8.74.0\"",
            "\"prettier\": \"3.10.2\"",
        ] {
            assert!(package.contains(pin), "{package}");
        }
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
            let files = render(kind, &test_vars(&options(kind))).unwrap();
            assert!(!files.contains_key("mise.toml"), "{kind} has no mise.toml");
        }
    }

    #[test]
    fn env_example_is_not_ignored() {
        let files = render("base", &test_vars(&options("base"))).unwrap();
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
        let files = render("web", &test_vars(&options)).unwrap();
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
        for pin in [
            "\"html-validate\": \"11.27.0\"",
            "\"prettier\": \"3.10.2\"",
            "\"stylelint\": \"18.2.0\"",
            "\"stylelint-config-standard\": \"41.1.0\"",
            "\"typescript\": \"7.0.2\"",
        ] {
            assert!(package.contains(pin), "{package}");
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
        let files = render("sveltekit", &test_vars(&options)).unwrap();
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
        for pin in [
            "\"@sveltejs/kit\": \"3.5.0\"",
            "\"@sveltejs/adapter-static\": \"4.0.1\"",
            "\"svelte\": \"5.60.2\"",
            "\"typescript\": \"6.0.3\"",
            "\"#lib/*\": \"./src/lib/*\"",
        ] {
            assert!(package.contains(pin), "{package}");
        }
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
        let files = render("astro", &test_vars(&options)).unwrap();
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
        for pin in [
            "\"astro\": \"7.4.14\"",
            "\"@astrojs/check\": \"0.9.12\"",
            "\"typescript\": \"6.0.3\"",
            "\"vitest\": \"5.1.2\"",
        ] {
            assert!(package.contains(pin), "{package}");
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
        let steps = next_steps(&options, Some(&Repository::Colocated), None);
        let github: Vec<&String> = steps.iter().rev().take(5).rev().collect();
        assert!(github[0].contains("gh repo create someone/sample-site --private --source ."));
        assert!(
            github[1].contains("jj push --bookmark main")
                && github[1].contains("git push -u origin main")
        );
        assert!(github[2].contains("repos/someone/sample-site/private-vulnerability-reporting"));
        assert!(github[3].contains("`land`") && github[3].contains("`LAND_DEPLOY_KEY`"));
        assert!(github[4].contains("signed commits") && github[4].contains("only bypass actor"));
        // `base` has no CI workflow, so there is no `Checks` job to require.
        assert!(!github[4].contains("`Checks`"));
        assert!(!steps.iter().any(|s| s.contains("jj isn't installed")));
        assert!(!steps.iter().any(|s| s.contains(UNPINNED)));
        let git_only = next_steps(&options, Some(&Repository::Git), None);
        assert!(git_only[0].contains("jj isn't installed"));
    }

    #[test]
    fn a_kind_with_ci_asks_for_its_checks_to_be_required() {
        let steps = next_steps(&options("rust"), Some(&Repository::Colocated), None);
        let ruleset = steps.last().unwrap();
        assert!(ruleset.contains("`Checks` job"), "{ruleset}");
        assert!(has_ci("rust") && has_ci("typescript") && !has_ci("base"));
    }

    #[test]
    fn an_unpinned_land_workflow_says_how_to_pin_it() {
        let steps = next_steps(
            &options("base"),
            Some(&Repository::Colocated),
            Some("could not resolve host"),
        );
        let tag = release_tag();
        let note = steps
            .iter()
            .find(|s| s.contains(UNPINNED))
            .expect("a note on pinning land.yml");
        assert!(note.contains("could not resolve host"), "{note}");
        assert!(
            note.contains(&format!(
                "git ls-remote {QUICKENING_REMOTE} 'refs/tags/{tag}^{{}}'"
            )),
            "{note}"
        );
    }

    #[test]
    fn the_release_tag_names_the_commit_it_points_to() {
        let tag = "v0.2.0";
        let tagged = "1111111111111111111111111111111111111111";
        let object = "2222222222222222222222222222222222222222";
        // An annotated tag: the `^{}` line names the commit, the other the tag object.
        let annotated = format!("{object}\trefs/tags/v0.2.0\n{tagged}\trefs/tags/v0.2.0^{{}}\n");
        assert_eq!(tagged_commit(&annotated, tag).as_deref(), Some(tagged));
        // A lightweight tag names the commit itself.
        let lightweight = format!("{tagged}\trefs/tags/v0.2.0\n");
        assert_eq!(tagged_commit(&lightweight, tag).as_deref(), Some(tagged));
        assert_eq!(tagged_commit("", tag), None);
        assert_eq!(
            tagged_commit(&format!("{tagged}\trefs/tags/v0.2.1\n"), tag),
            None
        );
        assert_eq!(tagged_commit("not-a-sha\trefs/tags/v0.2.0\n", tag), None);
    }

    #[test]
    fn every_kind_lands_through_a_pinned_landing_workflow() {
        let version = env!("CARGO_PKG_VERSION");
        for (kind, _) in KINDS {
            let files = render(kind, &test_vars(&options(kind))).unwrap();
            let land = &files[".github/workflows/land.yml"];
            assert!(
                land.contains(&format!(
                    "    uses: vixygrey/quickening/.github/workflows/landing.yml@{TEST_LANDING_COMMIT} # v{version}\n"
                )),
                "{kind}: {land}"
            );
            assert!(land.contains("  workflow_dispatch:\n"), "{kind}");
            assert!(
                land.contains("pull-request: ${{ fromJSON(inputs.pull-request) }}\n"),
                "{kind}"
            );
            // Landing sees only the secrets passed to it, so the deploy key is passed, and
            // nothing else (#75).
            assert!(
                land.contains(
                    "    secrets:\n      LAND_DEPLOY_KEY: ${{ secrets.LAND_DEPLOY_KEY }}\n"
                ),
                "{kind}: {land}"
            );
            assert_eq!(
                land.matches("secrets.").count(),
                1,
                "{kind}: only the deploy key"
            );
            assert!(!land.contains("secrets: inherit\n"), "{kind}");
            // Dependabot moves the pin, so every kind watches the workflows.
            let dependabot = &files[".github/dependabot.yml"];
            assert!(
                dependabot.contains("- package-ecosystem: github-actions\n"),
                "{kind}: {dependabot}"
            );
            // AGENTS.md and CONTRIBUTING.md say how pull requests land.
            assert!(
                files["AGENTS.md"].contains("quickening land-check <number>"),
                "{kind}"
            );
            assert!(
                files["CONTRIBUTING.md"].contains("`Land` workflow"),
                "{kind}"
            );
        }
    }

    /// The commands a kind's CI workflow runs after setting up its tools, in order.
    fn ci_checks(files: &BTreeMap<String, String>) -> Vec<String> {
        files[".github/workflows/ci.yml"]
            .lines()
            .filter_map(|line| line.trim().strip_prefix("- run: "))
            .filter(|run| *run != "rustup toolchain install")
            .filter(|run| *run != "pnpm install --frozen-lockfile")
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn every_kind_with_checks_has_a_ci_workflow_that_runs_them() {
        for (kind, _) in KINDS {
            let files = render(kind, &test_vars(&options(kind))).unwrap();
            let Some(workflow) = files.get(".github/workflows/ci.yml") else {
                assert_eq!(*kind, "base", "{kind} has no CI workflow");
                continue;
            };
            assert!(workflow.contains("group: ci-${{ github.ref }}\n"), "{kind}");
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
    fn quickenings_templates_workflow_runs_every_kinds_checks() {
        let workflow = include_str!("../.github/workflows/templates.yml");
        let mut tested = Vec::new();
        let mut lines = workflow.lines();
        while let Some(line) = lines.next() {
            let Some(kind) = line.trim().strip_prefix("- kind: ") else {
                continue;
            };
            let checks = lines
                .next()
                .unwrap()
                .trim()
                .strip_prefix("checks: ")
                .unwrap();
            let files = render(kind, &test_vars(&options(kind))).unwrap();
            assert_eq!(checks, ci_checks(&files).join(" && "), "{kind}");
            tested.push(kind);
        }
        let with_ci: Vec<&str> = KINDS
            .iter()
            .map(|(kind, _)| *kind)
            .filter(|kind| *kind != "base")
            .collect();
        tested.sort_unstable();
        let mut expected = with_ci.clone();
        expected.sort_unstable();
        assert_eq!(tested, expected, "every kind with a CI workflow is tested");
    }

    #[test]
    fn prettier_leaves_the_markdown_lint_configuration_parseable_by_rumdl() {
        // Prettier writes a trailing comma in a .jsonc file, which rumdl can't parse:
        // it then ignores the file without saying so (ADR-0015). Every kind that runs
        // Prettier on the whole project turns trailing commas off for that file.
        for (kind, _) in KINDS {
            let files = render(kind, &test_vars(&options(kind))).unwrap();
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
    fn pnpm_refuses_versions_younger_than_dependabots_cooldown() {
        // A version Dependabot would still be waiting on must not install either, so a
        // template pinned by hand to a too-young release fails templates.yml (ADR-0019).
        for (kind, _) in KINDS {
            let files = render(kind, &test_vars(&options(kind))).unwrap();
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
        // input, so the two must match or the job lints with an older rumdl (ADR-0015).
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
        let files = render("web", &test_vars(&options("web"))).unwrap();
        assert!(files["package.json"].contains("stylelint \\\"site/**/*.css\\\""));
        assert!(files[".stylelintrc.json"].contains("stylelint-config-standard"));
        assert!(files["AGENTS.md"].contains("the CSS with stylelint"));
    }

    #[test]
    fn commit_types_include_sec() {
        let files = render("base", &test_vars(&options("base"))).unwrap();
        let types = files["AGENTS.md"]
            .lines()
            .find(|line| line.starts_with("- **Types:**"))
            .unwrap();
        for kind in ["`feat`", "`fix`", "`perf`", "`revert`", "`sec`"] {
            assert!(types.contains(kind), "{types}");
        }
        let own = include_str!("../AGENTS.md");
        assert!(
            own.lines().any(|line| line == types),
            "Quickening's own AGENTS.md lists the same types"
        );
    }

    #[test]
    fn every_kind_scans_for_secrets_at_commit_and_push() {
        for (kind, _) in KINDS {
            let files = render(kind, &test_vars(&options(kind))).unwrap();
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
            // changes no file: a secret added and then removed leaves none (ADR-0018).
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
                files["AGENTS.md"].contains("Push with `jj push`, never plain `jj git push`."),
                "{kind}"
            );
        }
    }

    #[test]
    fn civil_dates_are_right() {
        assert_eq!(civil_date(0), "1970-01-01");
        assert_eq!(civil_date(11_016), "2000-02-29");
        assert_eq!(civil_date(20_800), "2026-12-13");
    }

    #[test]
    fn writes_into_a_new_directory_and_refuses_a_full_one() {
        let root = std::env::temp_dir().join(format!("quickening-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let vars = test_vars(&options("base"));
        let files = render("base", &vars).unwrap();
        write_files(&root, &files).unwrap();
        assert!(root.join(".assets/BRAND.md").is_file());
        assert!(matches!(
            write_files(&root, &files),
            Err(Error::NotEmpty(_))
        ));
        fs::remove_dir_all(&root).unwrap();
    }
}
