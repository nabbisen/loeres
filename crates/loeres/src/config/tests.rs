use super::*;

const STEP: Step<f64> = Step::Uniform(0.5);

fn box_config() -> BoxConfig<f64> {
    BoxConfig::new(STEP, 1e-9)
}

fn constrained_config() -> ConstrainedConfig<f64> {
    ConstrainedConfig::new(STEP, 1e-9, 1e-8)
}

#[test]
fn new_fills_the_tools_defaults_and_keeps_the_arguments() {
    let config = box_config();
    assert_eq!(config.step, STEP);
    assert_eq!(config.max_iterations, 5_000);
    assert_eq!(config.tolerance, 1e-9);
    let config = constrained_config();
    assert_eq!(config.step, STEP);
    assert_eq!(config.max_iterations, 5_000);
    assert_eq!(config.tolerance, 1e-9);
    assert_eq!(config.projection_max_sweeps, 100_000);
    assert_eq!(config.projection_tolerance, 1e-8);
    assert_eq!(box_config().validate(), Ok(()));
    assert_eq!(constrained_config().validate(), Ok(()));
}

/// Every tolerance follows one rule.
#[test]
fn a_tolerance_is_finite_and_not_negative() {
    let cases = [
        (0.0, Ok(())),
        (-0.0, Ok(())),
        (-1.0, Err(Fault::Negative)),
        (f64::NAN, Err(Fault::NotFinite)),
        (f64::INFINITY, Err(Fault::NotFinite)),
        (f64::NEG_INFINITY, Err(Fault::NotFinite)),
    ];
    for (value, expected) in cases {
        let of = |input| match expected {
            Ok(()) => Ok(()),
            Err(Fault::NotFinite) => Err(not_finite(input)),
            Err(fault) => Err(invalid(input, fault)),
        };
        let mut config = box_config();
        config.tolerance = value;
        assert_eq!(config.validate(), of(Input::Tolerance), "{value}");
        let mut config = constrained_config();
        config.tolerance = value;
        assert_eq!(config.validate(), of(Input::Tolerance), "{value}");
        let mut config = constrained_config();
        config.projection_tolerance = value;
        let expected = of(Input::ProjectionTolerance);
        assert_eq!(config.validate(), expected, "{value}");
    }
}

#[test]
fn a_step_is_finite_and_greater_than_zero() {
    let cases = [
        (0.0, invalid(Input::Step, Fault::NotPositive)),
        (-1.0, invalid(Input::Step, Fault::NotPositive)),
        (f64::NAN, not_finite(Input::Step)),
        (f64::INFINITY, not_finite(Input::Step)),
        (f64::NEG_INFINITY, not_finite(Input::Step)),
    ];
    for (value, expected) in cases {
        let mut config = box_config();
        config.step = Step::Uniform(value);
        assert_eq!(config.validate(), Err(expected), "{value}");
        let mut config = constrained_config();
        config.step = Step::Uniform(value);
        assert_eq!(config.validate(), Err(expected), "{value}");
    }
}

/// Each neighbouring pair of fields broken at once: the first is named.
#[test]
fn the_fields_are_checked_in_the_stated_order() {
    type Break = fn(&mut ConstrainedConfig<f64>);
    let faults: [(Break, SolverError); 5] = [
        (
            |c| c.max_iterations = 0,
            invalid(Input::MaxIterations, Fault::NotPositive),
        ),
        (
            |c| c.projection_max_sweeps = 0,
            invalid(Input::ProjectionMaxSweeps, Fault::NotPositive),
        ),
        (
            |c| c.tolerance = -1.0,
            invalid(Input::Tolerance, Fault::Negative),
        ),
        (
            |c| c.projection_tolerance = -1.0,
            invalid(Input::ProjectionTolerance, Fault::Negative),
        ),
        (
            |c| c.step = Step::Uniform(0.0),
            invalid(Input::Step, Fault::NotPositive),
        ),
    ];
    for pair in faults.windows(2) {
        let [(first, expected), (second, _)] = pair else {
            panic!("windows of two");
        };
        let mut config = constrained_config();
        first(&mut config);
        second(&mut config);
        assert_eq!(config.validate(), Err(*expected));
    }

    let mut config = box_config();
    config.max_iterations = 0;
    config.tolerance = -1.0;
    let expected = invalid(Input::MaxIterations, Fault::NotPositive);
    assert_eq!(config.validate(), Err(expected));
    let mut config = box_config();
    config.tolerance = -1.0;
    config.step = Step::Uniform(0.0);
    let expected = invalid(Input::Tolerance, Fault::Negative);
    assert_eq!(config.validate(), Err(expected));
}
