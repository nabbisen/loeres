use std::path::Path;

use super::{
    Expectation, PushWorkflow, changed_files, expectation, push_workflows, read_workflow_sources,
    workflow_name,
};

fn source(path: &str, text: &str) -> (String, String) {
    (path.to_owned(), text.to_owned())
}

fn filtered(paths: &[&str]) -> PushWorkflow {
    PushWorkflow {
        name: "published-identity".to_owned(),
        paths: Some(paths.iter().map(|path| (*path).to_owned()).collect()),
    }
}

fn changed(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn push_workflows_reads_branches_and_paths_and_ignores_other_triggers() {
    let workflows = [
        source(
            "ci.yml",
            "name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\n",
        ),
        source(
            "published-identity.yml",
            "name: published-identity\n\n# why\non:\n  push:\n    branches: [main]\n\
             # a comment at the margin does not end the block\n    paths: [\"CHANGELOG.md\"]\n  \
             workflow_dispatch:\n",
        ),
        source(
            "release.yml",
            "name: release\non:\n  push:\n    tags: [\"[0-9]+.[0-9]+.[0-9]+\"]\n",
        ),
        source(
            "release-page.yml",
            "name: release page\non:\n  workflow_run:\n    workflows: [\"release\"]\n",
        ),
    ];
    assert_eq!(
        push_workflows(&workflows).unwrap(),
        vec![
            PushWorkflow {
                name: "ci".to_owned(),
                paths: None
            },
            filtered(&["CHANGELOG.md"]),
        ]
    );
}

#[test]
fn a_filter_under_a_later_key_is_not_the_push_filter() {
    let workflows = [source(
        "ci.yml",
        "name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\n    paths-ignore: [\"x\"]\n",
    )];
    assert_eq!(push_workflows(&workflows).unwrap()[0].paths, None);
}

#[test]
fn a_path_filtered_workflow_is_required_when_the_commit_changes_a_listed_path() {
    let workflow = filtered(&["CHANGELOG.md", "Cargo.toml"]);
    let result = expectation(&workflow, &changed(&["README.md", "CHANGELOG.md"]));
    assert_eq!(
        result,
        Expectation::PathsChanged(changed(&["CHANGELOG.md"]))
    );
    assert!(result.is_required());
    assert!(result.describe().contains("CHANGELOG.md"));
}

#[test]
fn a_path_filtered_workflow_is_not_required_when_the_commit_changes_none() {
    let workflow = filtered(&["CHANGELOG.md"]);
    // A file of the same name in a subdirectory is not the listed path.
    let result = expectation(&workflow, &changed(&["docs/CHANGELOG.md", "README.md"]));
    assert_eq!(
        result,
        Expectation::PathsUnchanged(changed(&["CHANGELOG.md"]))
    );
    assert!(!result.is_required());
    assert!(result.describe().starts_with("not required"));
}

#[test]
fn a_workflow_without_a_path_filter_is_always_required() {
    let workflow = PushWorkflow {
        name: "ci".to_owned(),
        paths: None,
    };
    assert_eq!(expectation(&workflow, &[]), Expectation::Unfiltered);
    assert!(Expectation::Unfiltered.is_required());
}

#[test]
fn push_workflows_fails_closed_on_every_filter_it_does_not_read() {
    for (case, push) in [
        (
            "paths-ignore",
            "  push:\n    branches: [main]\n    paths-ignore: [\"docs/a.md\"]\n",
        ),
        (
            "a star glob",
            "  push:\n    branches: [main]\n    paths: [\"docs/**\"]\n",
        ),
        (
            "a negation",
            "  push:\n    branches: [main]\n    paths: [\"a.md\", \"!b.md\"]\n",
        ),
        (
            "a block list",
            "  push:\n    branches: [main]\n    paths:\n      - \"a.md\"\n",
        ),
        (
            "an empty list",
            "  push:\n    branches: [main]\n    paths: []\n",
        ),
        (
            "a comma inside a name",
            "  push:\n    branches: [main]\n    paths: [\"a,b.md\"]\n",
        ),
        ("paths without branches", "  push:\n    paths: [\"a.md\"]\n"),
        (
            "a flow mapping",
            "  push: {branches: [main], paths-ignore: [a.md]}\n",
        ),
    ] {
        let workflows = [source("odd.yml", &format!("name: odd\non:\n{push}"))];
        let error = push_workflows(&workflows).expect_err(case);
        assert!(error.contains("odd.yml"), "{case}: {error}");
    }
}

#[test]
fn push_workflows_fails_closed_without_a_name_field() {
    let workflows = [source(
        "mystery.yml",
        "on:\n  push:\n    branches: [main]\n",
    )];
    let error = push_workflows(&workflows).unwrap_err();
    assert!(error.contains("mystery.yml"), "{error}");
}

#[test]
fn workflow_name_reads_the_first_lines_name_field() {
    assert_eq!(workflow_name("name: ci\non:\n"), Some("ci".to_owned()));
    assert_eq!(
        workflow_name("name: release page\non:\n"),
        Some("release page".to_owned())
    );
    assert_eq!(workflow_name("on:\n  push:\n"), None);
}

#[test]
fn changed_files_fails_closed_for_a_commit_this_clone_cannot_list() {
    let error = changed_files(&"0".repeat(40)).expect_err("no such commit");
    assert!(error.contains("cannot list the files"), "{error}");
}

/// A workflow `odd` whose triggers are `on`.
fn odd(on: &str) -> [(String, String); 1] {
    [source("odd.yml", &format!("name: odd\n{on}"))]
}

/// `0.33.0` S5 (review 212 N1): what this tool cannot classify is refused by
/// name, never skipped.
#[test]
fn push_workflows_refuses_every_trigger_it_cannot_classify() {
    for (case, on) in [
        ("a bare push", "on:\n  push:\n  pull_request:\n"),
        (
            "branches-ignore alone",
            "on:\n  push:\n    branches-ignore: [dev]\n",
        ),
        (
            "tags beside branches-ignore",
            "on:\n  push:\n    tags: [v1]\n    branches-ignore: [dev]\n",
        ),
        (
            "an unknown filter",
            "on:\n  push:\n    branches: [main]\n    types: [a]\n",
        ),
        ("an inline list", "on: [push]\n"),
        ("an inline word", "on: push\n"),
        ("an inline mapping", "on: {push: {branches: [main]}}\n"),
        ("a block sequence", "on:\n  - push\n"),
        (
            "a block sequence at the margin",
            "on:\n- push\n- pull_request\n",
        ),
        ("a quoted on", "\"on\":\n  push:\n    branches: [main]\n"),
        ("a quoted push", "on:\n  'push':\n    branches: [main]\n"),
        ("a merge key", "on:\n  <<: *triggers\n"),
        ("no on", "jobs:\n  a:\n"),
        ("nothing under on", "on:\njobs:\n  a:\n"),
        (
            "a line indented less than the first",
            "on:\n    pull_request:\n  push:\n    branches: [main]\n",
        ),
        ("a tab", "on:\n  pull_request:\n\tpush:\n"),
    ] {
        let error = push_workflows(&odd(on)).expect_err(case);
        assert!(error.contains("odd.yml"), "{case}: {error}");
    }
}

#[test]
fn push_workflows_watches_a_push_to_branches_however_it_is_indented() {
    for (case, on) in [
        ("four spaces", "on:\n    push:\n        branches: [main]\n"),
        ("one space", "on:\n push:\n  branches: [main]\n"),
        (
            "a block list of branches",
            "on:\n  push:\n    branches:\n      - main\n",
        ),
        (
            "list items level with their key",
            "on:\n  push:\n    branches:\n    - main\n",
        ),
        (
            "a comment after on",
            "on: # why\n  push:\n    branches: [main]\n",
        ),
        (
            "branches beside tags",
            "on:\n  push:\n    tags: [v1]\n    branches: [main]\n",
        ),
    ] {
        let found = push_workflows(&odd(on)).expect(case);
        assert_eq!(
            found,
            vec![PushWorkflow {
                name: "odd".to_owned(),
                paths: None
            }],
            "{case}"
        );
    }
}

#[test]
fn push_workflows_does_not_watch_a_tag_push_or_no_push() {
    for (case, on) in [
        ("tags", "on:\n  push:\n    tags: [v1]\n"),
        ("tags-ignore", "on:\n  push:\n    tags-ignore: [v1]\n"),
        ("no push", "on:\n  workflow_dispatch:\n"),
        (
            "a push below another trigger",
            "on:\n  workflow_run:\n    workflows: [push]\n",
        ),
        (
            "a push outside on",
            "on:\n  workflow_dispatch:\njobs:\n  push:\n    runs-on: x\n",
        ),
    ] {
        assert_eq!(push_workflows(&odd(on)).expect(case), vec![], "{case}");
    }
}

/// Every workflow in the tree can be classified, and the ones a push to `main`
/// runs are watched.
#[test]
fn every_workflow_in_the_tree_is_classified() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows");
    let found = push_workflows(&read_workflow_sources(&directory).unwrap()).unwrap();
    let names: Vec<&str> = found.iter().map(|w| w.name.as_str()).collect();
    for name in ["ci", "msrv", "no-std", "published-identity"] {
        assert!(names.contains(&name), "{names:?}");
    }
    assert!(!names.contains(&"release"), "{names:?}");
}
