//! What a solve has done, counted, and the deadline and work limit it is held
//! to (RFC 083).
//!
//! One counter for a solve. A unit is about one entry of `Q` or `A` read, and
//! what is read is charged where it is read, before it is. The loop never reads
//! more entries of `Q` and `A` than it has counted; nothing before the loop is
//! counted.

use std::cell::Cell;
use std::time::Instant;

use loeres::{SolveReport, SolverError};

use crate::solve::ClusterExecutionContext;

/// How much work runs between two readings of the clock.
const CLOCK_EVERY: u64 = 100_000;

/// Which of the two limits stopped a solve.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Limit {
    Time,
    Work,
}

impl Limit {
    /// The report of a solve this limit stopped after `executed` completed
    /// iterations.
    pub(super) fn report(self, executed: u32) -> SolveReport {
        match self {
            Self::Time => SolveReport::not_converged_time_limit(executed),
            Self::Work => SolveReport::not_converged_work_limit(executed),
        }
    }
}

pub(super) struct Meter<'a> {
    ctx: &'a ClusterExecutionContext,
    n: u64,
    m: u64,
    used: Cell<u64>,
    /// The count at which the clock is next read.
    clock_due: Cell<u64>,
    /// The limit that has stopped something.
    stopped: Cell<Option<Limit>>,
}

fn units(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

impl<'a> Meter<'a> {
    /// A counter at zero for a solve of `n` variables and `m` rows.
    pub(super) fn new(ctx: &'a ClusterExecutionContext, n: usize, m: usize) -> Self {
        #[cfg(test)]
        tests::watch::started();
        Self {
            ctx,
            n: units(n),
            m: units(m),
            used: Cell::new(0),
            clock_due: Cell::new(0),
            stopped: Cell::new(None),
        }
    }

    fn add(&self, count: u64) {
        self.used.set(self.used.get().saturating_add(count));
        #[cfg(test)]
        tests::watch::counted(self.used.get());
    }

    /// A gradient: `n·n + 10`. Also the sizes of its terms that the bound
    /// takes.
    pub(super) fn gradient(&self) {
        self.add(self.n.saturating_mul(self.n).saturating_add(10));
    }

    /// `readings` readings of the rows from end to end, each
    /// `m·(n + 8) + n + 10`.
    pub(super) fn rows(&self, readings: u64) {
        let across = self.m.saturating_mul(self.n.saturating_add(8));
        let one = across.saturating_add(self.n).saturating_add(10);
        self.add(one.saturating_mul(readings));
    }

    /// The prices on one variable, read a variable at a time: `m + 8`.
    pub(super) fn column(&self) {
        self.add(self.m.saturating_add(8));
    }

    /// Asked where a step may be stopped: before an iteration, a projection
    /// sweep, a refinement pass, and a gradient a custom test asks for. `false`
    /// once a limit is reached, and [`stopped`](Self::stopped) then names it.
    ///
    /// The clock is read at the first of these places, and then at the next one
    /// after 100,000 units have run since; with no deadline, never.
    ///
    /// # Errors
    ///
    /// [`SolverError::Cancelled`] where a limit is reached and the solve is
    /// cancelled too: cancellation comes before either limit.
    pub(super) fn may_start(&self) -> Result<bool, SolverError> {
        if self.stopped.get().is_some() {
            return Ok(false);
        }
        let used = self.used.get();
        let limit = if self.ctx.work_limit().is_some_and(|most| used >= most) {
            Some(Limit::Work)
        } else if let Some(deadline) = self.ctx.deadline() {
            let due = used >= self.clock_due.get();
            if due {
                self.clock_due.set(used.saturating_add(CLOCK_EVERY));
            }
            (due && Instant::now() >= deadline).then_some(Limit::Time)
        } else {
            None
        };
        if limit.is_none() {
            return Ok(true);
        }
        if self.ctx.is_cancelled() {
            return Err(SolverError::Cancelled);
        }
        self.stopped.set(limit);
        Ok(false)
    }

    /// The limit that has stopped something, if one has.
    pub(super) fn stopped(&self) -> Option<Limit> {
        self.stopped.get()
    }
}

/// The `go_on` a convexity check is given (RFC 083 §3.3): no once the solve is
/// cancelled or its deadline has passed. Nothing is counted for the check, and
/// with no deadline the clock is not read.
pub(super) struct Halt<'a> {
    ctx: &'a ClusterExecutionContext,
    told: Option<Told>,
}

/// Why a check was told to stop.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Told {
    Cancelled,
    Deadline,
}

impl<'a> Halt<'a> {
    pub(super) fn new(ctx: &'a ClusterExecutionContext) -> Self {
        Self { ctx, told: None }
    }

    pub(super) fn go_on(&mut self) -> bool {
        if self.ctx.is_cancelled() {
            self.told = Some(Told::Cancelled);
        } else if self.told.is_none() && self.ctx.deadline().is_some_and(|at| Instant::now() >= at)
        {
            self.told = Some(Told::Deadline);
        }
        self.told.is_none()
    }

    /// Whether the deadline has stopped a check.
    pub(super) fn out_of_time(&self) -> bool {
        self.told == Some(Told::Deadline)
    }

    /// What a check's `answer` stands for. It is decided by what `go_on`
    /// answered, not by the error: `None` where the deadline stopped the check,
    /// and the answer itself where nothing did, a `Cancelled` of the check's
    /// own among them.
    ///
    /// # Errors
    ///
    /// [`SolverError::Cancelled`] where the solve was cancelled, and else the
    /// check's own.
    pub(super) fn answered<T>(
        &self,
        answer: Result<T, SolverError>,
    ) -> Result<Option<T>, SolverError> {
        match self.told {
            Some(Told::Cancelled) => Err(SolverError::Cancelled),
            Some(Told::Deadline) => Ok(None),
            None => answer.map(Some),
        }
    }
}

#[cfg(test)]
mod tests;
