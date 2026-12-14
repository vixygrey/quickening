//! `quickening land-check <pull request>`: whether a pull request may land on the
//! repository's default branch, and which commit to push (ADR-0020).
//!
//! The `Land` workflow pushes that commit with a deploy key that bypasses every rule on
//! the branch, so this check stands in for each rule the bypass skips. It reads the rules
//! that apply to the branch from GitHub, verifies every rule it knows, and refuses any
//! rule or setting it does not know, so a new rule can never be bypassed without being
//! checked.
//!
//! Rules the push itself enforces need no check: the push is a plain, non-force update of
//! an existing branch, so `deletion` and `non_fast_forward` hold, and Git rejects a stale
//! head.
//!
//! Quickening has no dependencies (ADR-0005), so GitHub's JSON is never parsed here: each
//! request runs through `gh api --jq` with a filter that turns the response into
//! tab-separated lines, and fails when a field is missing or has the wrong type.

use std::fmt;
use std::io;
use std::process::Command;

/// How many commits GitHub's compare endpoint returns in one response.
const MAX_COMPARED_COMMITS: usize = 250;

/// Check-run conclusions that satisfy a required status check, as GitHub counts them for
/// branch protection.
const PASSING_CONCLUSIONS: &[&str] = &["success", "neutral", "skipped"];

/// jq functions every filter starts with: each passes a value of the expected type
/// through as text, and fails on anything else, so a changed response is an error.
const JQ_PRELUDE: &str = r#"
def want_str: if type == "string" then . else error("expected a string, got \(type)") end;
def want_num: if type == "number" then tostring else error("expected a number, got \(type)") end;
def want_bool: if type == "boolean" then tostring else error("expected a boolean, got \(type)") end;
def want_list: if type == "array" then . else error("expected a list, got \(type)") end;
"#;

/// `repos/{owner}/{repo}`: owner, name, default branch.
const REPOSITORY_FILTER: &str = r#"
[(.owner.login | want_str), (.name | want_str), (.default_branch | want_str)] | @tsv
"#;

/// `repos/{owner}/{repo}/pulls/{number}`: state, draft, base branch, head commit.
const PULL_FILTER: &str = r#"
[(.state | want_str), (.draft | want_bool), (.base.ref | want_str), (.head.sha | want_str)] | @tsv
"#;

/// `repos/{owner}/{repo}/branches/{branch}`: the branch's commit.
const BRANCH_FILTER: &str = r#"
[(.commit.sha | want_str)] | @tsv
"#;

/// `repos/{owner}/{repo}/compare/{base}...{head}`: a `compare` line with the status and
/// the total number of commits, then a `commit` line for each commit returned.
const COMPARE_FILTER: &str = r#"
(["compare", (.status | want_str), (.total_commits | want_num)] | @tsv),
(.commits | want_list | .[]
  | ["commit",
     (.sha | want_str),
     (.parents | want_list | length | tostring),
     (.commit.verification.verified | want_bool),
     (.commit.verification.reason | want_str)]
  | @tsv)
"#;

/// One page of `repos/{owner}/{repo}/rules/branches/{branch}`: a `rule` line for each
/// rule, followed by a `param` line for each of its parameters, with the value's JSON type
/// and its text (a list's length; nothing for an object or null), and a `check` line for
/// each required status check, with its name and app.
const RULES_FILTER: &str = r#"
want_list | .[]
| (["rule", (.type | want_str)] | @tsv),
  ((.parameters // {})
   | if type == "object" then . else error("expected parameters to be an object, got \(type)") end
   | to_entries[]
   | (["param", .key, (.value | type),
       (.value | if type == "array" then length | tostring
                 elif type == "object" or type == "null" then ""
                 else tostring end)] | @tsv),
     (if .key == "required_status_checks" and (.value | type) == "array" then
        .value[]
        | if type == "object" then . else error("expected a required status check to be an object, got \(type)") end
        | ["check", (.context // "" | want_str), (.integration_id // "" | tostring)]
        | @tsv
      else empty end))
"#;

/// One page of `repos/{owner}/{repo}/commits/{sha}/check-runs`: id, name, status,
/// conclusion (empty until it has one), and app id (empty when GitHub names none).
const RUNS_FILTER: &str = r#"
.check_runs | want_list | .[]
| [(.id | want_num), (.name | want_str), (.status | want_str),
   (.conclusion // "" | want_str), (.app.id // "" | tostring)]
| @tsv
"#;

/// The GraphQL review threads: whether more threads exist than were returned, and how
/// many of those returned are unresolved.
const THREADS_FILTER: &str = r#"
.data.repository.pullRequest.reviewThreads
| if type == "object" then . else error("expected reviewThreads, got \(type)") end
| [(.pageInfo.hasNextPage | want_bool),
   (.nodes | want_list | map(.isResolved | want_bool | select(. == "false")) | length | tostring)]
| @tsv
"#;

const THREADS_QUERY: &str = "query($owner: String!, $name: String!, $number: Int!) { \
     repository(owner: $owner, name: $name) { pullRequest(number: $number) { \
     reviewThreads(first: 100) { pageInfo { hasNextPage } nodes { isResolved } } } } }";

/// Why `land-check` couldn't answer, or why the pull request may not land.
#[derive(Debug)]
pub enum Error {
    Spawn { request: String, source: io::Error },
    GitHub { request: String, reason: String },
    Unreadable { what: &'static str, reason: String },
    Refused { number: u64, findings: Vec<Finding> },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Spawn { request, source } => write!(
                f,
                "Could not run `{request}`: {source}.\n\
                 Install the GitHub CLI (`gh`), then run land-check again."
            ),
            Error::GitHub { request, reason } => write!(
                f,
                "`{request}` failed: {reason}\n\
                 Check that `gh` is logged in (or GH_TOKEN is set) with read access to the \
                 repository, its pull requests, and its checks, then run land-check again."
            ),
            Error::Unreadable { what, reason } => write!(
                f,
                "Could not read {what} from GitHub's answer: {reason}.\n\
                 GitHub's response may have changed; report it on \
                 https://github.com/vixygrey/quickening/issues."
            ),
            Error::Refused { number, findings } => {
                write!(f, "Pull request #{number} may not land:")?;
                for finding in findings {
                    write!(f, "\n- {finding}")?;
                }
                Ok(())
            }
        }
    }
}

/// One reason a pull request may not land, and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub problem: String,
    pub fix: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\n  next: {}", self.problem, self.fix)
    }
}

/// The pull request as GitHub reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PullRequest {
    state: String,
    draft: bool,
    base: String,
    head: String,
}

/// One commit the pull request adds to the default branch.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Commit {
    sha: String,
    parents: usize,
    verified: bool,
    reason: String,
}

/// How the head commit relates to the default branch.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Comparison {
    /// `ahead` when the head is a fast-forward of the default branch.
    status: String,
    total: usize,
    commits: Vec<Commit>,
}

/// A rule parameter's value: its JSON type, with the text of a scalar and the length of a
/// list, which is all the judgement needs.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    List(usize),
    Object,
}

/// One required status check: its name, and the app that must report it, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RequiredCheck {
    context: String,
    app: Option<u64>,
}

/// One rule that applies to the default branch.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule {
    kind: String,
    parameters: Vec<(String, Value)>,
    /// The entries of the `required_status_checks` parameter, when it is a list.
    checks: Vec<RequiredCheck>,
}

/// One check run on the head commit.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CheckRun {
    id: u64,
    name: String,
    status: String,
    conclusion: Option<String>,
    app: Option<u64>,
}

/// The pull request's review threads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Threads {
    unresolved: usize,
    /// False when GitHub has more threads than one response returned.
    complete: bool,
}

/// Everything the check reads from GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Facts {
    number: u64,
    default_branch: String,
    pull: PullRequest,
    comparison: Comparison,
    rules: Vec<Rule>,
    runs: Vec<CheckRun>,
    threads: Threads,
}

/// Reads the facts for pull request `number` through `gh` and judges them. The result is
/// the commit to push.
pub fn check(number: u64) -> Result<String, Error> {
    judge(&fetch(number)?).map_err(|findings| Error::Refused { number, findings })
}

/// Decides whether the pull request may land. Every refusal says what to do next.
fn judge(facts: &Facts) -> Result<String, Vec<Finding>> {
    let mut findings = Vec::new();
    let mut refuse = |problem: String, fix: &str| {
        findings.push(Finding {
            problem,
            fix: fix.to_string(),
        });
    };
    let pull = &facts.pull;
    let branch = &facts.default_branch;
    if pull.state != "open" {
        refuse(
            format!("it is {}, not open", pull.state),
            "land only an open pull request",
        );
    }
    if pull.draft {
        refuse(
            "it is a draft".to_string(),
            "mark it ready for review, then run Land again",
        );
    }
    if &pull.base != branch {
        refuse(
            format!("it targets `{}`, not `{branch}`", pull.base),
            "change its base branch, then run Land again",
        );
    }
    let comparison = &facts.comparison;
    match comparison.status.as_str() {
        "ahead" => {}
        "identical" => refuse(
            format!("it adds no commit that `{branch}` does not already have"),
            "close the pull request",
        ),
        other => refuse(
            format!("its head commit is not a fast-forward of `{branch}` ({other})"),
            "rebase it on the default branch, wait for its checks, then run Land again",
        ),
    }
    if comparison.total > comparison.commits.len() {
        refuse(
            format!(
                "it adds {} commits, and GitHub returned only {} to check",
                comparison.total,
                comparison.commits.len()
            ),
            "split it into smaller pull requests",
        );
    }
    for rule in &facts.rules {
        judge_rule(rule, facts, &mut refuse);
    }
    if findings.is_empty() {
        Ok(pull.head.clone())
    } else {
        Err(findings)
    }
}

/// What a refusal of a rule or setting land-check doesn't know asks for.
const TEACH: &str = "take the rule or setting off the default branch, or ask for land-check \
                     to verify it in an issue on vixygrey/quickening";

/// The verdict for one rule.
fn judge_rule(rule: &Rule, facts: &Facts, refuse: &mut impl FnMut(String, &str)) {
    let commits = &facts.comparison.commits;
    match rule.kind.as_str() {
        // The Land push is a plain update of an existing branch.
        "deletion" | "non_fast_forward" => {}
        "required_linear_history" => {
            for commit in commits.iter().filter(|commit| commit.parents != 1) {
                refuse(
                    format!("commit {} is a merge commit", short(&commit.sha)),
                    "rebase the branch so it has no merge commits, then run Land again",
                );
            }
        }
        "required_signatures" => {
            for commit in commits.iter().filter(|commit| !commit.verified) {
                refuse(
                    format!(
                        "commit {} has no verified signature ({})",
                        short(&commit.sha),
                        commit.reason
                    ),
                    "sign it with a key on its author's GitHub account, push the branch, \
                     then run Land again",
                );
            }
        }
        "pull_request" => judge_pull_request_rule(&rule.parameters, facts, refuse),
        "required_status_checks" => judge_status_checks(rule, facts, refuse),
        other => refuse(
            format!(
                "a `{other}` rule applies to the default branch, and land-check cannot verify it"
            ),
            TEACH,
        ),
    }
}

/// The `pull_request` rule. Settings that need approving reviews are refused, because
/// nothing here can verify them yet.
fn judge_pull_request_rule(
    parameters: &[(String, Value)],
    facts: &Facts,
    refuse: &mut impl FnMut(String, &str),
) {
    for (name, value) in parameters {
        let unverifiable = match name.as_str() {
            "required_approving_review_count" => *value != Value::Number("0".into()),
            "require_code_owner_review" | "require_last_push_approval" => {
                *value != Value::Bool(false)
            }
            "required_reviewers" => !matches!(value, Value::Null | Value::List(0)),
            "required_review_thread_resolution" => {
                if *value != Value::Bool(false) {
                    judge_threads(facts, refuse);
                }
                false
            }
            // These change nothing when no approving review is required, which the
            // settings above guarantee, or apply only to GitHub's merge button, which Land
            // does not use.
            "dismiss_stale_reviews_on_push"
            | "dismissal_restriction"
            | "require_extra_approval_for_unattributed_changes"
            | "allowed_merge_methods" => false,
            _ => true,
        };
        if unverifiable {
            refuse(
                format!(
                    "the `pull_request` rule's `{name}` setting is not one land-check can verify"
                ),
                TEACH,
            );
        }
    }
}

fn judge_threads(facts: &Facts, refuse: &mut impl FnMut(String, &str)) {
    if !facts.threads.complete {
        refuse(
            "it has more review threads than land-check reads".to_string(),
            "resolve review threads until fewer than 100 remain, then run Land again",
        );
    } else if facts.threads.unresolved > 0 {
        refuse(
            format!(
                "it has {} unresolved review thread(s)",
                facts.threads.unresolved
            ),
            "resolve every review thread, then run Land again",
        );
    }
}

/// The `required_status_checks` rule. Each required check must have passed on the head
/// commit, judged by its most recent run from the required app.
fn judge_status_checks(rule: &Rule, facts: &Facts, refuse: &mut impl FnMut(String, &str)) {
    let head = short(&facts.pull.head);
    for (name, value) in &rule.parameters {
        match name.as_str() {
            "required_status_checks" => {
                if !matches!(value, Value::List(_)) {
                    refuse(
                        "the required status checks are not a list".to_string(),
                        "report the rule's shape in an issue on vixygrey/quickening",
                    );
                    continue;
                }
                for required in &rule.checks {
                    if required.context.is_empty() {
                        refuse(
                            "a required status check has no name".to_string(),
                            "name the check in the rule on GitHub, then run Land again",
                        );
                        continue;
                    }
                    judge_check_run(required, &head, &facts.runs, refuse);
                }
            }
            // A fast-forward head is up to date with the branch, which is all the strict
            // policy asks. The branch already exists.
            "strict_required_status_checks_policy" | "do_not_enforce_on_create" => {}
            other => refuse(
                format!(
                    "the `required_status_checks` rule's `{other}` setting is not one \
                     land-check can verify"
                ),
                TEACH,
            ),
        }
    }
}

fn judge_check_run(
    required: &RequiredCheck,
    head: &str,
    runs: &[CheckRun],
    refuse: &mut impl FnMut(String, &str),
) {
    let context = &required.context;
    let latest = runs
        .iter()
        .filter(|run| &run.name == context && (required.app.is_none() || run.app == required.app))
        .max_by_key(|run| run.id);
    match latest {
        None => refuse(
            format!("required check `{context}` has not run on {head}"),
            "wait for CI on the head commit, then run Land again",
        ),
        Some(run) if run.status != "completed" => refuse(
            format!(
                "required check `{context}` is still {} on {head}",
                run.status
            ),
            "wait for it to finish, then run Land again",
        ),
        Some(run) => {
            let conclusion = run.conclusion.as_deref().unwrap_or("none");
            if !PASSING_CONCLUSIONS.contains(&conclusion) {
                refuse(
                    format!("required check `{context}` concluded `{conclusion}` on {head}"),
                    "fix the failure, push, wait for the checks, then run Land again",
                );
            }
        }
    }
}

fn short(sha: &str) -> String {
    sha.chars().take(7).collect()
}

// ---- Reading the facts from GitHub ----

/// Reads every fact through the GitHub CLI, which uses `GH_TOKEN` in CI and the
/// developer's login locally. `{owner}/{repo}` comes from `GH_REPO` or the current
/// repository.
fn fetch(number: u64) -> Result<Facts, Error> {
    let [owner, name, default_branch] = fields::<3>(
        &gh(&["api", "repos/{owner}/{repo}"], REPOSITORY_FILTER)?,
        "the repository",
    )?;
    let pull = parse_pull(&gh(
        &["api", &format!("repos/{{owner}}/{{repo}}/pulls/{number}")],
        PULL_FILTER,
    )?)?;
    let [base] = fields::<1>(
        &gh(
            &[
                "api",
                &format!("repos/{{owner}}/{{repo}}/branches/{default_branch}"),
            ],
            BRANCH_FILTER,
        )?,
        "the default branch",
    )?;
    let comparison = parse_comparison(&gh(
        &[
            "api",
            &format!(
                "repos/{{owner}}/{{repo}}/compare/{base}...{}?per_page={MAX_COMPARED_COMMITS}",
                pull.head
            ),
        ],
        COMPARE_FILTER,
    )?)?;
    let rules = parse_rules(&gh(
        &[
            "api",
            "--paginate",
            &format!("repos/{{owner}}/{{repo}}/rules/branches/{default_branch}"),
        ],
        RULES_FILTER,
    )?)?;
    let runs = parse_runs(&gh(
        &[
            "api",
            "--paginate",
            &format!(
                "repos/{{owner}}/{{repo}}/commits/{}/check-runs?per_page=100&filter=all",
                pull.head
            ),
        ],
        RUNS_FILTER,
    )?)?;
    let threads = parse_threads(&gh(
        &[
            "api",
            "graphql",
            "-f",
            &format!("query={THREADS_QUERY}"),
            "-f",
            &format!("owner={owner}"),
            "-f",
            &format!("name={name}"),
            "-F",
            &format!("number={number}"),
        ],
        THREADS_FILTER,
    )?)?;
    Ok(Facts {
        number,
        default_branch,
        pull,
        comparison,
        rules,
        runs,
        threads,
    })
}

/// The full jq program for `filter`: the shared functions, then the filter.
fn program(filter: &str) -> String {
    format!("{JQ_PRELUDE}{filter}")
}

/// Runs `gh` with `args` and the jq `filter`, and returns what it printed.
fn gh(args: &[&str], filter: &str) -> Result<String, Error> {
    let request = format!("gh {}", args.join(" "));
    let output = Command::new("gh")
        .args(args)
        .arg("--jq")
        .arg(program(filter))
        .output()
        .map_err(|source| Error::Spawn {
            request: request.clone(),
            source,
        })?;
    if !output.status.success() {
        return Err(Error::GitHub {
            request,
            reason: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    String::from_utf8(output.stdout).map_err(|_| Error::Unreadable {
        what: "GitHub's answer",
        reason: format!("`{request}` printed text that is not UTF-8"),
    })
}

/// Splits one line of jq's `@tsv` output into its fields, undoing its escapes.
fn split_tsv(line: &str) -> Vec<String> {
    line.split('\t')
        .map(|field| {
            let mut out = String::with_capacity(field.len());
            let mut chars = field.chars();
            while let Some(c) = chars.next() {
                if c != '\\' {
                    out.push(c);
                    continue;
                }
                match chars.next() {
                    Some('t') => out.push('\t'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            }
            out
        })
        .collect()
}

fn records(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(split_tsv)
        .collect()
}

fn unreadable(what: &'static str, reason: impl Into<String>) -> Error {
    Error::Unreadable {
        what,
        reason: reason.into(),
    }
}

/// The one line `text` holds, as exactly `N` fields.
fn fields<const N: usize>(text: &str, what: &'static str) -> Result<[String; N], Error> {
    match <[Vec<String>; 1]>::try_from(records(text)) {
        Ok([line]) => <[String; N]>::try_from(line)
            .map_err(|line| unreadable(what, format!("expected {N} fields, got {}", line.len()))),
        Err(lines) => Err(unreadable(
            what,
            format!("expected one line, got {}", lines.len()),
        )),
    }
}

fn boolean(text: &str, what: &'static str) -> Result<bool, Error> {
    match text {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(unreadable(what, format!("`{other}` is not true or false"))),
    }
}

fn count<T: std::str::FromStr>(text: &str, what: &'static str) -> Result<T, Error> {
    text.parse()
        .map_err(|_| unreadable(what, format!("`{text}` is not a whole number")))
}

/// An optional app id: empty when GitHub names none.
fn app(text: &str, what: &'static str) -> Result<Option<u64>, Error> {
    if text.is_empty() {
        Ok(None)
    } else {
        count(text, what).map(Some)
    }
}

fn parse_pull(text: &str) -> Result<PullRequest, Error> {
    let what = "the pull request";
    let [state, draft, base, head] = fields::<4>(text, what)?;
    Ok(PullRequest {
        state,
        draft: boolean(&draft, what)?,
        base,
        head,
    })
}

fn parse_comparison(text: &str) -> Result<Comparison, Error> {
    let what = "the comparison";
    let mut lines = records(text).into_iter();
    let (status, total) = match lines.next().as_deref() {
        Some([tag, status, total]) if tag == "compare" => (status.clone(), count(total, what)?),
        _ => return Err(unreadable(what, "no `compare` line first")),
    };
    let commits = lines
        .map(|line| match line.as_slice() {
            [tag, sha, parents, verified, reason] if tag == "commit" => Ok(Commit {
                sha: sha.clone(),
                parents: count(parents, what)?,
                verified: boolean(verified, what)?,
                reason: reason.clone(),
            }),
            _ => Err(unreadable(what, "a line is not a `commit` line")),
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok(Comparison {
        status,
        total,
        commits,
    })
}

fn parse_value(kind: &str, text: &str, what: &'static str) -> Result<Value, Error> {
    Ok(match kind {
        "null" => Value::Null,
        "boolean" => Value::Bool(boolean(text, what)?),
        "number" => Value::Number(text.to_string()),
        "string" => Value::Text(text.to_string()),
        "array" => Value::List(count(text, what)?),
        "object" => Value::Object,
        other => return Err(unreadable(what, format!("`{other}` is not a JSON type"))),
    })
}

fn parse_rules(text: &str) -> Result<Vec<Rule>, Error> {
    let what = "the branch rules";
    let mut rules: Vec<Rule> = Vec::new();
    for line in records(text) {
        match line.as_slice() {
            [tag, kind] if tag == "rule" => rules.push(Rule {
                kind: kind.clone(),
                parameters: Vec::new(),
                checks: Vec::new(),
            }),
            [tag, name, kind, value] if tag == "param" => rules
                .last_mut()
                .ok_or_else(|| unreadable(what, "a parameter comes before any rule"))?
                .parameters
                .push((name.clone(), parse_value(kind, value, what)?)),
            [tag, context, id] if tag == "check" => rules
                .last_mut()
                .ok_or_else(|| unreadable(what, "a status check comes before any rule"))?
                .checks
                .push(RequiredCheck {
                    context: context.clone(),
                    app: app(id, what)?,
                }),
            _ => {
                return Err(unreadable(
                    what,
                    "a line is not a rule, parameter, or check",
                ));
            }
        }
    }
    Ok(rules)
}

fn parse_runs(text: &str) -> Result<Vec<CheckRun>, Error> {
    let what = "the check runs";
    records(text)
        .into_iter()
        .map(|line| match line.as_slice() {
            [id, name, status, conclusion, app_id] => Ok(CheckRun {
                id: count(id, what)?,
                name: name.clone(),
                status: status.clone(),
                conclusion: (!conclusion.is_empty()).then(|| conclusion.clone()),
                app: app(app_id, what)?,
            }),
            _ => Err(unreadable(what, "a line does not have 5 fields")),
        })
        .collect()
}

fn parse_threads(text: &str) -> Result<Threads, Error> {
    let what = "the review threads";
    let [more, unresolved] = fields::<2>(text, what)?;
    Ok(Threads {
        unresolved: count(&unresolved, what)?,
        complete: !boolean(&more, what)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "1111111111111111111111111111111111111111";

    fn rule(kind: &str, parameters: &[(&str, Value)]) -> Rule {
        Rule {
            kind: kind.to_string(),
            parameters: parameters
                .iter()
                .map(|(name, value)| (name.to_string(), value.clone()))
                .collect(),
            checks: Vec::new(),
        }
    }

    fn required(context: &str) -> RequiredCheck {
        RequiredCheck {
            context: context.to_string(),
            app: Some(15368),
        }
    }

    fn run(id: u64, name: &str, conclusion: &str) -> CheckRun {
        CheckRun {
            id,
            name: name.to_string(),
            status: "completed".to_string(),
            conclusion: Some(conclusion.to_string()),
            app: Some(15368),
        }
    }

    /// The rules Malefica's `protect-main` had when its Land was written, with every
    /// requirement met.
    fn facts() -> Facts {
        let mut status_checks = rule(
            "required_status_checks",
            &[
                ("do_not_enforce_on_create", Value::Bool(false)),
                ("required_status_checks", Value::List(2)),
                ("strict_required_status_checks_policy", Value::Bool(true)),
            ],
        );
        status_checks.checks = vec![required("Checks"), required("deny")];
        Facts {
            number: 36,
            default_branch: "main".to_string(),
            pull: PullRequest {
                state: "open".to_string(),
                draft: false,
                base: "main".to_string(),
                head: HEAD.to_string(),
            },
            comparison: Comparison {
                status: "ahead".to_string(),
                total: 1,
                commits: vec![Commit {
                    sha: HEAD.to_string(),
                    parents: 1,
                    verified: true,
                    reason: "valid".to_string(),
                }],
            },
            rules: vec![
                rule("deletion", &[]),
                rule("non_fast_forward", &[]),
                rule("required_linear_history", &[]),
                rule(
                    "pull_request",
                    &[
                        ("allowed_merge_methods", Value::List(1)),
                        ("dismiss_stale_reviews_on_push", Value::Bool(true)),
                        ("require_code_owner_review", Value::Bool(false)),
                        (
                            "require_extra_approval_for_unattributed_changes",
                            Value::Bool(true),
                        ),
                        ("require_last_push_approval", Value::Bool(false)),
                        ("required_approving_review_count", Value::Number("0".into())),
                        ("required_review_thread_resolution", Value::Bool(true)),
                        ("required_reviewers", Value::List(0)),
                    ],
                ),
                status_checks,
                rule("required_signatures", &[]),
            ],
            runs: vec![run(1, "Checks", "success"), run(2, "deny", "success")],
            threads: Threads {
                unresolved: 0,
                complete: true,
            },
        }
    }

    fn problems(facts: &Facts) -> Vec<String> {
        match judge(facts) {
            Ok(_) => Vec::new(),
            Err(findings) => findings.into_iter().map(|f| f.problem).collect(),
        }
    }

    #[test]
    fn a_pull_request_that_meets_every_rule_lands_its_head_commit() {
        assert_eq!(judge(&facts()), Ok(HEAD.to_string()));
    }

    #[test]
    fn every_refusal_names_the_pull_request_and_a_next_step() {
        let mut facts = facts();
        facts.pull.draft = true;
        let findings = judge(&facts).unwrap_err();
        assert!(findings[0].fix.contains("run Land again"));
        let error = Error::Refused {
            number: 36,
            findings,
        };
        assert_eq!(
            error.to_string(),
            "Pull request #36 may not land:\n- it is a draft\n  next: mark it ready for \
             review, then run Land again"
        );
    }

    #[test]
    fn closed_draft_and_mistargeted_pull_requests_are_refused() {
        let mut facts = facts();
        facts.pull.state = "closed".to_string();
        facts.pull.draft = true;
        facts.pull.base = "release".to_string();
        let found = problems(&facts);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found[0].contains("closed"));
        assert!(found[1].contains("draft"));
        assert!(found[2].contains("`release`"));
    }

    #[test]
    fn only_a_fast_forward_lands() {
        for (status, expected) in [
            ("behind", "not a fast-forward"),
            ("diverged", "not a fast-forward"),
            ("identical", "adds no commit"),
        ] {
            let mut facts = facts();
            facts.comparison.status = status.to_string();
            let found = problems(&facts);
            assert_eq!(found.len(), 1, "{status}: {found:?}");
            assert!(found[0].contains(expected), "{status}: {found:?}");
        }
    }

    #[test]
    fn commits_beyond_what_github_returned_are_refused() {
        let mut facts = facts();
        facts.comparison.total = 251;
        assert!(problems(&facts)[0].contains("251 commits"));
    }

    #[test]
    fn unsigned_and_merge_commits_are_refused() {
        let mut facts = facts();
        facts.comparison.commits.push(Commit {
            sha: "2222222222222222222222222222222222222222".to_string(),
            parents: 2,
            verified: false,
            reason: "unsigned".to_string(),
        });
        facts.comparison.total = 2;
        let found = problems(&facts);
        assert_eq!(
            found,
            [
                "commit 2222222 is a merge commit",
                "commit 2222222 has no verified signature (unsigned)"
            ]
        );
    }

    #[test]
    fn without_the_rules_unsigned_and_merge_commits_land() {
        // Each check belongs to its rule: a branch without them doesn't get them.
        let mut facts = facts();
        facts.rules.retain(|rule| {
            rule.kind != "required_signatures" && rule.kind != "required_linear_history"
        });
        facts.comparison.commits[0].parents = 2;
        facts.comparison.commits[0].verified = false;
        assert!(problems(&facts).is_empty());
    }

    #[test]
    fn required_checks_must_pass_on_the_head_commit() {
        let mut missing = facts();
        missing.runs.retain(|run| run.name != "deny");
        assert_eq!(
            problems(&missing),
            [format!(
                "required check `deny` has not run on {}",
                &HEAD[..7]
            )]
        );

        let mut failed = facts();
        failed.runs[0].conclusion = Some("failure".to_string());
        assert!(problems(&failed)[0].contains("concluded `failure`"));

        let mut running = facts();
        running.runs[1].status = "in_progress".to_string();
        running.runs[1].conclusion = None;
        assert!(problems(&running)[0].contains("is still in_progress"));
    }

    #[test]
    fn the_most_recent_run_of_a_check_decides() {
        let mut rerun_passed = facts();
        rerun_passed.runs[0].conclusion = Some("failure".to_string());
        rerun_passed.runs.push(run(10, "Checks", "success"));
        assert!(problems(&rerun_passed).is_empty());

        let mut rerun_failed = facts();
        rerun_failed.runs.push(run(10, "deny", "failure"));
        assert_eq!(problems(&rerun_failed).len(), 1);
    }

    #[test]
    fn a_check_from_another_app_does_not_count() {
        let mut facts = facts();
        facts.runs[1].app = Some(1);
        assert!(problems(&facts)[0].contains("`deny` has not run"));
    }

    #[test]
    fn a_check_with_no_required_app_counts_from_any_app() {
        let mut facts = facts();
        facts.rules[4].checks[1].app = None;
        facts.runs[1].app = None;
        assert!(problems(&facts).is_empty());
    }

    #[test]
    fn neutral_and_skipped_conclusions_pass() {
        let mut facts = facts();
        facts.runs[0].conclusion = Some("neutral".to_string());
        facts.runs[1].conclusion = Some("skipped".to_string());
        assert!(problems(&facts).is_empty());
    }

    #[test]
    fn unresolved_or_unread_review_threads_are_refused() {
        let mut unresolved = facts();
        unresolved.threads.unresolved = 2;
        assert!(problems(&unresolved)[0].contains("2 unresolved"));

        let mut unread = facts();
        unread.threads.complete = false;
        assert!(problems(&unread)[0].contains("more review threads"));

        let mut not_required = facts();
        not_required.rules[3].parameters[6].1 = Value::Bool(false);
        not_required.threads.unresolved = 2;
        assert!(problems(&not_required).is_empty());
    }

    #[test]
    fn review_settings_land_check_cannot_verify_are_refused() {
        for (name, value) in [
            ("required_approving_review_count", Value::Number("1".into())),
            ("require_code_owner_review", Value::Bool(true)),
            ("require_last_push_approval", Value::Bool(true)),
            ("required_reviewers", Value::List(1)),
            ("a_setting_github_adds_later", Value::Bool(false)),
        ] {
            let mut facts = facts();
            let parameters = &mut facts.rules[3].parameters;
            parameters.retain(|(existing, _)| existing != name);
            parameters.push((name.to_string(), value));
            let found = problems(&facts);
            assert_eq!(found.len(), 1, "{name}: {found:?}");
            assert!(found[0].contains(&format!("`{name}`")), "{found:?}");
        }
    }

    #[test]
    fn unknown_rules_and_status_check_settings_are_refused() {
        let mut unknown_rule = facts();
        unknown_rule.rules.push(rule("merge_queue", &[]));
        assert!(problems(&unknown_rule)[0].contains("`merge_queue` rule"));

        let mut unknown_setting = facts();
        unknown_setting.rules[4]
            .parameters
            .push(("a_setting_github_adds_later".to_string(), Value::Bool(true)));
        assert!(problems(&unknown_setting)[0].contains("`a_setting_github_adds_later`"));

        let mut unnamed = facts();
        unnamed.rules[4].checks.push(RequiredCheck {
            context: String::new(),
            app: Some(1),
        });
        assert!(problems(&unnamed)[0].contains("has no name"));

        let mut not_a_list = facts();
        not_a_list.rules[4].parameters[1].1 = Value::Object;
        assert!(problems(&not_a_list)[0].contains("not a list"));
    }

    // ---- The jq filters, run with jq on recorded responses ----

    /// Runs `filter` with jq on `json`, as `gh api --jq` runs it on a response. `jq` must
    /// be installed to run the tests; CI's runners have it.
    fn jq(filter: &str, json: &str) -> Result<String, String> {
        use std::io::Write as _;
        use std::process::Stdio;
        let mut child = Command::new("jq")
            .arg("-r")
            .arg(program(filter))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the tests need jq installed, to test land-check's filters");
        child
            .stdin
            .take()
            .expect("stdin is piped")
            .write_all(json.as_bytes())
            .expect("jq should read the response");
        let output = child.wait_with_output().expect("jq should finish");
        if output.status.success() {
            Ok(String::from_utf8(output.stdout).expect("jq prints UTF-8"))
        } else {
            Err(String::from_utf8_lossy(&output.stderr).into_owned())
        }
    }

    #[test]
    fn the_repository_and_branch_are_read() {
        let text = jq(
            REPOSITORY_FILTER,
            r#"{"owner": {"login": "vixygrey"}, "name": "briarcrypt", "default_branch": "main"}"#,
        )
        .unwrap();
        assert_eq!(
            fields::<3>(&text, "the repository").unwrap(),
            ["vixygrey", "briarcrypt", "main"]
        );
        let text = jq(
            BRANCH_FILTER,
            &format!(r#"{{"commit": {{"sha": "{HEAD}"}}}}"#),
        )
        .unwrap();
        assert_eq!(fields::<1>(&text, "the branch").unwrap(), [HEAD]);
    }

    #[test]
    fn the_pull_request_is_read() {
        let text = jq(
            PULL_FILTER,
            &format!(
                r#"{{"state": "open", "draft": false, "base": {{"ref": "main"}}, "head": {{"sha": "{HEAD}"}}}}"#
            ),
        )
        .unwrap();
        assert_eq!(parse_pull(&text).unwrap(), facts().pull);
    }

    #[test]
    fn the_comparison_is_read() {
        let text = jq(
            COMPARE_FILTER,
            &format!(
                r#"{{"status": "ahead", "total_commits": 1, "commits": [{{
                    "sha": "{HEAD}", "parents": [{{"sha": "0"}}],
                    "commit": {{"verification": {{"verified": true, "reason": "valid"}}}}
                }}]}}"#
            ),
        )
        .unwrap();
        assert_eq!(parse_comparison(&text).unwrap(), facts().comparison);
    }

    #[test]
    fn the_rules_are_read() {
        // Briarcrypt's protect-main, as GitHub returned it on 2026-12-14, with a status
        // check rule added.
        let text = jq(
            RULES_FILTER,
            r#"[
              {"type": "deletion"},
              {"type": "non_fast_forward", "parameters": null},
              {"type": "pull_request", "parameters": {
                "allowed_merge_methods": ["rebase"],
                "required_approving_review_count": 0,
                "required_review_thread_resolution": true,
                "required_reviewers": [],
                "dismissal_restriction": {"users": []}
              }},
              {"type": "required_status_checks", "parameters": {
                "required_status_checks": [
                  {"context": "Checks", "integration_id": 15368},
                  {"context": "zizmor"}
                ],
                "strict_required_status_checks_policy": true
              }}
            ]"#,
        )
        .unwrap();
        let rules = parse_rules(&text).unwrap();
        assert_eq!(rules.len(), 4);
        assert_eq!(rules[0], rule("deletion", &[]));
        assert_eq!(rules[1], rule("non_fast_forward", &[]));
        assert_eq!(
            rules[2],
            rule(
                "pull_request",
                &[
                    ("allowed_merge_methods", Value::List(1)),
                    ("required_approving_review_count", Value::Number("0".into())),
                    ("required_review_thread_resolution", Value::Bool(true)),
                    ("required_reviewers", Value::List(0)),
                    ("dismissal_restriction", Value::Object),
                ]
            )
        );
        assert_eq!(
            rules[3].parameters,
            [
                ("required_status_checks".to_string(), Value::List(2)),
                (
                    "strict_required_status_checks_policy".to_string(),
                    Value::Bool(true)
                ),
            ]
        );
        assert_eq!(
            rules[3].checks,
            [
                required("Checks"),
                RequiredCheck {
                    context: "zizmor".to_string(),
                    app: None
                }
            ]
        );
    }

    #[test]
    fn text_with_tabs_and_newlines_survives_the_lines() {
        let text = jq(
            RULES_FILTER,
            r#"[{"type": "required_status_checks", "parameters": {"required_status_checks": [
                {"context": "a\tb\nc\\d"}
            ]}}]"#,
        )
        .unwrap();
        assert_eq!(
            parse_rules(&text).unwrap()[0].checks[0].context,
            "a\tb\nc\\d"
        );
    }

    #[test]
    fn the_check_runs_are_read() {
        let text = jq(
            RUNS_FILTER,
            r#"{"check_runs": [
              {"id": 151823645018, "name": "Checks", "status": "completed", "conclusion": "success", "app": {"id": 15368}},
              {"id": 2, "name": "deny", "status": "queued", "conclusion": null, "app": null}
            ]}"#,
        )
        .unwrap();
        let runs = parse_runs(&text).unwrap();
        assert_eq!(runs[0].id, 151_823_645_018);
        assert_eq!(runs[0].app, Some(15368));
        assert_eq!(runs[1].conclusion, None);
        assert_eq!(runs[1].app, None);
    }

    #[test]
    fn the_review_threads_are_read() {
        let text = jq(
            THREADS_FILTER,
            r#"{"data": {"repository": {"pullRequest": {"reviewThreads": {
                "pageInfo": {"hasNextPage": false},
                "nodes": [{"isResolved": true}, {"isResolved": false}]
            }}}}}"#,
        )
        .unwrap();
        assert_eq!(
            parse_threads(&text).unwrap(),
            Threads {
                unresolved: 1,
                complete: true
            }
        );
    }

    #[test]
    fn a_missing_or_mistyped_field_fails_the_filter() {
        for (filter, json) in [
            (PULL_FILTER, r#"{"state": "open"}"#),
            (
                PULL_FILTER,
                r#"{"state": "open", "draft": "no", "base": {"ref": "main"}, "head": {"sha": "1"}}"#,
            ),
            (
                COMPARE_FILTER,
                r#"{"status": "ahead", "total_commits": 1, "commits": [{"sha": "1"}]}"#,
            ),
            (RULES_FILTER, r#"[{"parameters": {}}]"#),
            (RULES_FILTER, r#"[{"type": "x", "parameters": []}]"#),
            (RULES_FILTER, r#"{"type": "x"}"#),
            (
                RULES_FILTER,
                r#"[{"type": "required_status_checks", "parameters": {"required_status_checks": ["Checks"]}}]"#,
            ),
            (RUNS_FILTER, r#"{"runs": []}"#),
            (THREADS_FILTER, r#"{"data": {}}"#),
        ] {
            assert!(jq(filter, json).is_err(), "{json}");
        }
    }

    #[test]
    fn malformed_lines_are_errors() {
        assert!(parse_pull("open\tmaybe\tmain\t1\n").is_err());
        assert!(parse_pull("open\tfalse\tmain\n").is_err());
        assert!(parse_comparison("commit\t1\t1\ttrue\tvalid\n").is_err());
        assert!(parse_rules("param\tx\tboolean\ttrue\n").is_err());
        assert!(parse_rules("rule\tx\nparam\tx\tdate\t\n").is_err());
        assert!(parse_runs("1\tChecks\tcompleted\n").is_err());
        assert!(parse_threads("false\t1\nfalse\t1\n").is_err());
    }
}
