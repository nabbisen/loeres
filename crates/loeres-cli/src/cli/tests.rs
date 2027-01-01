use super::*;

#[test]
fn help_names_the_file_argument_as_required() {
    let error = command()
        .try_get_matches_from(["loeres"])
        .expect_err("a missing required FILE must be a usage error");
    assert_eq!(
        error.kind(),
        clap::error::ErrorKind::MissingRequiredArgument
    );
}

#[test]
fn a_single_file_argument_parses() {
    let matches = command()
        .try_get_matches_from(["loeres", "problem.toml"])
        .expect("one positional argument must parse");
    assert_eq!(
        matches.get_one::<String>(FILE_ARG).map(String::as_str),
        Some("problem.toml")
    );
}

#[test]
fn an_unrecognised_flag_is_a_usage_error() {
    // RFC 064 §9 M1: this is what makes status `2` `clap`'s own.
    let error = command()
        .try_get_matches_from(["loeres", "--not-a-real-flag"])
        .expect_err("an unknown flag must be refused");
    assert_eq!(error.kind(), clap::error::ErrorKind::UnknownArgument);
}

#[test]
fn every_claim_this_project_authors_appears_in_help() {
    let help = command().render_long_help().to_string();
    assert!(
        help.contains(ABOUT),
        "the about text is missing from --help"
    );
    assert!(
        help.contains(FILE_HELP),
        "the file argument's help text is missing from --help"
    );
    assert!(
        help.contains(PROBLEM_STATEMENT),
        "what is solved is missing from --help"
    );
    assert!(
        help.contains(EXAMPLE_PROBLEM),
        "the example problem is missing from --help"
    );
    assert!(
        help.contains(SECOND_SOLVE),
        "the second solve is missing from --help"
    );
}

#[test]
fn the_binary_name_is_loeres_not_the_crate_name() {
    // RFC 064 D-b: the crate is `loeres-cli`; the command is `loeres`.
    assert_eq!(BIN_NAME, "loeres");
    assert_ne!(BIN_NAME, env!("CARGO_PKG_NAME"));
}
