//! What a push to `main` owes: which workflows run on it, read from the
//! workflow files themselves (RFC 059 S5), and whether the watched commit
//! makes each one required.
//!
//! Line-based, matching `release_gate.rs`'s own established practice against
//! these same files: `xtask` has no YAML parser and `toml` is its only format
//! dependency (RFC 059 A1.3). So only the block form of `on.push` this
//! repository writes is read, and a filter written any other way is refused
//! rather than guessed at.

use std::path::Path;

use super::super::util::command_stdout;

/// Characters that make a `paths` entry a pattern rather than a file name.
const PATTERN_CHARACTERS: &[char] = &['*', '?', '+', '[', ']', '!', '\\', '"', '\''];

/// A workflow whose `on.push` names branches, with the `paths` filter beside
/// them when there is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PushWorkflow {
    pub(super) name: String,
    pub(super) paths: Option<Vec<String>>,
}

/// Whether a run of one push workflow is owed for the watched commit, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Expectation {
    /// No path filter: every push to the branch runs it.
    Unfiltered,
    /// The commit itself changes these listed paths, so the push that carried
    /// it matched the filter.
    PathsChanged(Vec<String>),
    /// The commit changes none of these listed paths. Not required: a run may
    /// still exist, because an earlier commit of the same push may match.
    PathsUnchanged(Vec<String>),
}

impl Expectation {
    pub(super) fn is_required(&self) -> bool {
        !matches!(self, Self::PathsUnchanged(_))
    }

    pub(super) fn describe(&self) -> String {
        match self {
            Self::Unfiltered => "required: no `paths` filter".to_owned(),
            Self::PathsChanged(matched) => format!(
                "required: this commit changes {}, listed in its `paths` filter",
                matched.join(", ")
            ),
            Self::PathsUnchanged(listed) => format!(
                "not required: this commit changes nothing in its `paths` filter ({}); a run \
                 that registers all the same is watched and must succeed",
                listed.join(", ")
            ),
        }
    }
}

pub(super) fn expectation(workflow: &PushWorkflow, changed: &[String]) -> Expectation {
    let Some(listed) = &workflow.paths else {
        return Expectation::Unfiltered;
    };
    let matched: Vec<String> = listed
        .iter()
        .filter(|path| changed.contains(path))
        .cloned()
        .collect();
    if matched.is_empty() {
        Expectation::PathsUnchanged(listed.clone())
    } else {
        Expectation::PathsChanged(matched)
    }
}

/// RFC 059 A1.3: the set is a fact about the workflow files, never a
/// parameter. Pure over `(path, source)` pairs so every branch is testable on
/// literals. Fails closed on a filter it does not read, and on a watched
/// workflow with no `name:` (`gh run list` reports by name, never filename).
pub(super) fn push_workflows(workflows: &[(String, String)]) -> Result<Vec<PushWorkflow>, String> {
    let mut found = Vec::new();
    for (path, source) in workflows {
        let Some(filters) = push_filters(source)
            .map_err(|reason| format!("{path}: {reason}; this tool does not read that"))?
        else {
            continue;
        };
        let value_of = |key: &str| {
            filters
                .iter()
                .find_map(|line| line.trim_start().strip_prefix(key))
        };
        if value_of("paths-ignore:").is_some() {
            return Err(format!(
                "{path} filters `push` with `paths-ignore`, which this tool does not read"
            ));
        }
        let paths = value_of("paths:")
            .map(|value| {
                literal_paths(value).ok_or_else(|| {
                    format!(
                        "{path} has a `push` `paths` filter this tool does not read: it reads \
                         a one-line `[...]` list of file names, with no pattern characters"
                    )
                })
            })
            .transpose()?;
        if value_of("branches:").is_none() {
            if paths.is_some() {
                return Err(format!(
                    "{path} filters `push` by `paths` with no `branches:`, so this tool cannot \
                     tell whether it runs on `main`"
                ));
            }
            continue;
        }
        let name = workflow_name(source)
            .ok_or_else(|| format!("{path} triggers on `push`/`branches:` but has no `name:`"))?;
        found.push(PushWorkflow { name, paths });
    }
    Ok(found)
}

/// The lines nested under the `push:` key of `on:`, comments and blank lines
/// removed; `None` when there is no such key. It is this nesting which
/// separates `ci.yml`'s `push: branches: [main]` from `release.yml`'s
/// `push: tags: [...]`.
fn push_filters(source: &str) -> Result<Option<Vec<&str>>, String> {
    let mut lines = source
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'));
    let Some(after_key) = lines.find_map(|line| line.strip_prefix("  push:")) else {
        return Ok(None);
    };
    let after_key = after_key.trim();
    if !after_key.is_empty() && !after_key.starts_with('#') {
        return Err(format!("`push:` is followed by `{after_key}` on its line"));
    }
    Ok(Some(
        lines
            .take_while(|line| line.len() - line.trim_start().len() > 2)
            .collect(),
    ))
}

/// The file names in `["a", "b"]`, or `None` for anything else.
fn literal_paths(value: &str) -> Option<Vec<String>> {
    let items = value.trim().strip_prefix('[')?.strip_suffix(']')?;
    items
        .split(',')
        .map(|item| {
            let item = item.trim();
            let name = ['"', '\'']
                .iter()
                .find_map(|quote| item.strip_prefix(*quote)?.strip_suffix(*quote))
                .unwrap_or(item);
            (!name.is_empty() && !name.contains(PATTERN_CHARACTERS)).then(|| name.to_owned())
        })
        .collect()
}

fn workflow_name(source: &str) -> Option<String> {
    source
        .lines()
        .next()?
        .strip_prefix("name: ")
        .map(|name| name.trim().to_owned())
}

pub(super) fn read_workflow_sources(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|error| format!("cannot read {}: {error}", dir.display()))?;
    let mut workflows = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read a directory entry: {error}"))?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("yml") {
            continue;
        }
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        workflows.push((path.display().to_string(), source));
    }
    workflows.sort();
    Ok(workflows)
}

/// The files `sha` changes against its first parent. `--no-renames` so that a
/// moved file is listed under both names.
pub(super) fn changed_files(sha: &str) -> Result<Vec<String>, String> {
    let parent = format!("{sha}^1");
    command_stdout(
        "git",
        &[
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            &parent,
            sha,
            "--",
        ],
    )
    .map(|output| {
        output
            .split('\0')
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect()
    })
    .ok_or_else(|| {
        format!(
            "cannot list the files {sha} changes against its first parent (the commit is not \
             in this clone, the history is shallow, or it has no parent)"
        )
    })
}

#[cfg(test)]
mod tests;
