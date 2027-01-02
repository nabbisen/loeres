//! RFC 083: what is counted, when the clock is read, and that a solve a limit
//! stops is the solve without it, stopped.

mod cases;
mod counting;
mod limits;

use std::time::{Duration, Instant};

use loeres::SolverError;

use super::{Limit, Meter};
use crate::runtime::{ClusterCancellationToken, ClusterValidationPolicy};
use crate::solve::ClusterExecutionContext;

/// What the kernels' loops count, seen from a test: a counting matrix checks,
/// at every read, that no more has been read than counted.
pub(super) mod watch {
    use std::cell::Cell;

    thread_local! {
        /// The reads of this thread.
        static READS: Cell<u64> = const { Cell::new(0) };
        /// The reads there were when the loop being watched began.
        static BEGAN: Cell<Option<u64>> = const { Cell::new(None) };
        static COUNTED: Cell<u64> = const { Cell::new(0) };
    }

    /// A solve has reached its loop.
    pub(crate) fn started() {
        BEGAN.set(Some(READS.get()));
        COUNTED.set(0);
    }

    pub(crate) fn counted(units: u64) {
        COUNTED.set(units);
    }

    /// One entry of `Q` or `A` is read.
    pub(crate) fn read() {
        READS.set(READS.get() + 1);
        if let Some(began) = BEGAN.get() {
            let (read, counted) = (READS.get() - began, COUNTED.get());
            assert!(read <= counted, "read {read} entries, counted {counted}");
        }
    }

    /// Stop watching. The count and the reads of the loop that was watched, or
    /// `None` where no solve reached one.
    pub(crate) fn finished() -> Option<(u64, u64)> {
        let began = BEGAN.take()?;
        Some((COUNTED.get(), READS.get() - began))
    }
}

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

/// The table of RFC 083 Amendment 2: a gradient `n·n + 10`, a reading of the
/// rows `m·(n + 8) + n + 10`, the prices on one variable `m + 8`.
#[test]
fn each_read_is_charged_as_the_table_has_it() {
    let context = context().with_work_limit(1_000_000);
    let meter = Meter::new(&context, 3, 5);
    let charged = |add: &dyn Fn()| {
        let before = meter.used.get();
        add();
        meter.used.get() - before
    };
    assert_eq!(charged(&|| meter.gradient()), 3 * 3 + 10);
    assert_eq!(charged(&|| meter.rows(1)), 5 * (3 + 8) + 3 + 10);
    assert_eq!(charged(&|| meter.rows(3)), 3 * (5 * (3 + 8) + 3 + 10));
    assert_eq!(charged(&|| meter.column()), 5 + 8);
    let _ = watch::finished();
}

#[test]
fn the_count_saturates() {
    let context = context();
    let meter = Meter::new(&context, usize::MAX, usize::MAX);
    meter.gradient();
    meter.rows(3);
    assert_eq!(meter.used.get(), u64::MAX);
    let _ = watch::finished();
}

/// A limit is reached once the count has reached it, and stays reached.
#[test]
fn no_step_starts_once_the_count_has_reached_the_limit() -> Result<(), SolverError> {
    let context = context().with_work_limit(19);
    let meter = Meter::new(&context, 3, 0);
    assert!(meter.may_start()?);
    assert_eq!(meter.stopped(), None);
    meter.gradient();
    assert!(!meter.may_start()?);
    assert_eq!(meter.stopped(), Some(Limit::Work));
    assert!(!meter.may_start()?);
    let _ = watch::finished();
    Ok(())
}

/// The clock is read before the first step, and then only once 100,000 units
/// have run since it was read.
#[test]
fn the_clock_is_read_first_and_then_every_hundred_thousand_units() -> Result<(), SolverError> {
    let context = context().with_deadline(Instant::now() + Duration::from_millis(40));
    let meter = Meter::new(&context, 1, 0);
    assert!(meter.may_start()?, "the deadline has not passed");
    std::thread::sleep(Duration::from_millis(60));
    // Each reading of the rows is 11 units: short of 100,000, then past it.
    meter.rows(9_090);
    assert!(
        meter.may_start()?,
        "read again after {} units",
        meter.used.get()
    );
    meter.rows(1);
    assert!(!meter.may_start()?);
    assert_eq!(meter.stopped(), Some(Limit::Time));

    // A deadline already passed is seen before the first step.
    let meter = Meter::new(&context, 1, 0);
    assert!(!meter.may_start()?);
    let _ = watch::finished();
    Ok(())
}

/// Cancellation comes before either limit.
#[test]
fn a_cancelled_solve_is_cancelled_and_not_stopped_by_a_limit() {
    let token = ClusterCancellationToken::new();
    token.cancel();
    let cancelled =
        ClusterExecutionContext::new(token, u32::MAX, ClusterValidationPolicy::ValidateAllInputs);
    for context in [
        cancelled.clone().with_work_limit(0),
        cancelled.with_deadline(Instant::now()),
    ] {
        let meter = Meter::new(&context, 1, 0);
        assert_eq!(meter.may_start(), Err(SolverError::Cancelled));
        assert_eq!(meter.stopped(), None);
    }
    let _ = watch::finished();
}
