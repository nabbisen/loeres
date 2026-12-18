use super::*;

/// Review 185 §3: "prove it at the boundary in both directions -- a value
/// just inside and just outside -- not only at the extremes." Both bounds
/// of `1e-4 ..= 1e6` are checked from each side; the extremes (a reader's
/// own `2.0`, and the subnormal that started this rule) are checked too,
/// but checking only those would not have caught a boundary off by one.
#[test]
fn render_f64_second_clause_is_plain_at_and_inside_the_lower_bound() {
    assert_eq!(render_f64_second_clause(1e-4), "0.0001");
    let just_inside = 1e-4 * 1.000_000_000_1;
    assert!(just_inside > 1e-4, "test fixture must be above the bound");
    assert!(!render_f64_second_clause(just_inside).contains('e'));
}

#[test]
fn render_f64_second_clause_is_scientific_just_below_the_lower_bound() {
    let just_below = 1e-4 * 0.999_999_999_9;
    assert!(just_below < 1e-4, "test fixture must be below the bound");
    let rendered = render_f64_second_clause(just_below);
    assert!(rendered.contains('e'), "{rendered}");
}

#[test]
fn render_f64_second_clause_is_plain_at_and_inside_the_upper_bound() {
    assert_eq!(render_f64_second_clause(1e6), "1000000");
    let just_inside = 1e6 * 0.999_999_999_9;
    assert!(just_inside < 1e6, "test fixture must be below the bound");
    assert!(!render_f64_second_clause(just_inside).contains('e'));
}

#[test]
fn render_f64_second_clause_is_scientific_just_above_the_upper_bound() {
    let just_above = 1e6 * 1.000_000_000_1;
    assert!(just_above > 1e6, "test fixture must be above the bound");
    let rendered = render_f64_second_clause(just_above);
    assert!(rendered.contains('e'), "{rendered}");
}

/// The rule is on magnitude, not sign: the same two edges, mirrored.
#[test]
fn render_f64_second_clause_boundary_holds_for_negative_values() {
    assert_eq!(render_f64_second_clause(-1e-4), "-0.0001");
    let just_below: f64 = -(1e-4 * 0.999_999_999_9);
    assert!(just_below.abs() < 1e-4);
    assert!(render_f64_second_clause(just_below).contains('e'));
    assert_eq!(render_f64_second_clause(-1e6), "-1000000");
    let just_above: f64 = -(1e6 * 1.000_000_000_1);
    assert!(just_above.abs() > 1e6);
    assert!(render_f64_second_clause(just_above).contains('e'));
}

#[test]
fn render_f64_second_clause_renders_zero_plainly() {
    assert_eq!(render_f64_second_clause(0.0), "0");
}

/// The reader's own `step_scale = 2.0` must come back as `2`, not `2e0`
/// (review 185 §3): the defect this rule replaces.
#[test]
fn render_f64_second_clause_shows_an_ordinary_value_as_the_reader_typed_it() {
    assert_eq!(render_f64_second_clause(2.0), "2");
}

/// The subnormal that motivated the rule in the first place (RFC 072 §0.5):
/// decimal would run past 400 characters, every one a zero.
#[test]
fn render_f64_second_clause_renders_a_subnormal_in_scientific_notation() {
    let rendered = render_f64_second_clause(1e-310);
    assert!(rendered.contains('e'), "{rendered}");
    assert!(rendered.len() < 20, "{rendered}");
}
