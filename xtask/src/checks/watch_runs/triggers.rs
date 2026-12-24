//! What a push to `main` owes: which workflows run on it, read from the
//! workflow files themselves (RFC 059 S5), and whether the watched commit
//! makes each one required.
//!
//! Line-based, matching `release_gate.rs`'s own established practice against
//! these same files: `xtask` has no YAML parser and `toml` is its only format
//! dependency (RFC 059 A1.3). So only the block form this repository writes is
//! read. Every workflow is a push to branches (watched), a push to tags only or
//! no push trigger (not watched), or refused by name: what cannot be classified
//! is never skipped.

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
        let paths = filters
            .iter()
            .find(|filter| filter.key == "paths")
            .map(|filter| {
                literal_paths(filter.value).ok_or_else(|| {
                    format!(
                        "{path} has a `push` `paths` filter this tool does not read: it reads \
                         a one-line `[...]` list of file names, with no pattern characters"
                    )
                })
            })
            .transpose()?;
        let name = workflow_name(source)
            .ok_or_else(|| format!("{path} triggers on `push`/`branches:` but has no `name:`"))?;
        found.push(PushWorkflow { name, paths });
    }
    Ok(found)
}

/// One `key: value` line of a block, with the lines nested under it.
struct Entry<'a> {
    key: &'a str,
    value: &'a str,
    nested: Vec<&'a str>,
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// The entries of a block: its lines at the first line's indentation, each with
/// what is nested under it. A list item at that indentation belongs to the key
/// above it, as YAML allows.
fn entries<'a>(block: &[&'a str]) -> Result<Vec<Entry<'a>>, String> {
    let own = block.first().map_or(0, |line| indentation(line));
    let mut entries: Vec<Entry<'a>> = Vec::new();
    for &line in block {
        let at = indentation(line);
        let text = line.trim();
        match entries.last_mut() {
            Some(entry) if at > own || (at == own && text.starts_with('-')) => {
                entry.nested.push(line);
                continue;
            }
            _ => {}
        }
        if at < own {
            return Err(format!("`{text}` is indented less than the line before it"));
        }
        let (key, value) = text
            .split_once(':')
            .filter(|(key, value)| {
                let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
                !key.is_empty()
                    && key.chars().all(plain)
                    && (value.is_empty() || value.starts_with(' '))
            })
            .ok_or_else(|| format!("`{text}` is not a plain `key:` line"))?;
        let value = value.trim();
        entries.push(Entry {
            key,
            value: if value.starts_with('#') { "" } else { value },
            nested: Vec::new(),
        });
    }
    Ok(entries)
}

/// The filters of a `push` that runs on branches; `None` for a workflow with no
/// `push` trigger or one for tags only. Anything else is an error, which the
/// caller names the file in.
fn push_filters(source: &str) -> Result<Option<Vec<Entry<'_>>>, String> {
    let lines: Vec<&str> = source
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .collect();
    if lines
        .iter()
        .any(|line| line.trim_start_matches(' ').starts_with('\t'))
    {
        return Err("a line is indented with a tab".to_owned());
    }
    let mut rest = lines.iter().copied();
    let after_on = rest
        .find_map(|line| line.strip_prefix("on:"))
        .ok_or("there is no `on:` line at the margin")?
        .trim();
    if !after_on.is_empty() && !after_on.starts_with('#') {
        return Err(format!("`on:` is followed by `{after_on}` on its line"));
    }
    let block: Vec<&str> = rest
        .take_while(|line| line.starts_with([' ', '-']))
        .collect();
    if block.is_empty() {
        return Err("`on:` has nothing under it".to_owned());
    }
    let Some(push) = entries(&block)?
        .into_iter()
        .find(|entry| entry.key == "push")
    else {
        return Ok(None);
    };
    if !push.value.is_empty() {
        return Err(format!(
            "`push:` is followed by `{}` on its line",
            push.value
        ));
    }
    let filters = entries(&push.nested)?;
    let has = |key: &str| filters.iter().any(|filter| filter.key == key);
    const READ: &[&str] = &["branches", "tags", "tags-ignore", "paths"];
    if let Some(unread) = filters.iter().find(|filter| !READ.contains(&filter.key)) {
        return Err(format!("`push` is filtered with `{}`", unread.key));
    }
    if has("branches") {
        return Ok(Some(filters));
    }
    if has("paths") {
        return Err("`push` is filtered by `paths` with no `branches:`".to_owned());
    }
    if has("tags") || has("tags-ignore") {
        return Ok(None);
    }
    Err("`push:` has no `branches` or `tags` filter".to_owned())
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
