//! What the typed cluster solves use and return (RFC 016): the box solve's
//! reusable single-scratch workspace ([`BoxWorkspace`])
//! and the record of a solve ([`ClusterRecord`]). The typed surface is primary;
//! the erased [`ClusterJob`](crate::solve::ClusterJob) adapters live in
//! `solve`. A problem is described by the traits of [`loeres::problem`], and a
//! solve configured by [`loeres::BoxConfig`] or [`loeres::ConstrainedConfig`].
//!
//! Server-only (`loeres-cluster`); never reachable from edge crates (zero-bleed).

use loeres::validation::{TrustedByCaller, ValidationScope};
use loeres::{ContiguousVectorAccessMut, Fault, FiniteScalar, Input, MetricScalar, SolverError};
use loeres_backend_std::DenseVector;

use crate::fault::bad_size;

/// `len` zeros, or [`SolverError::InvalidDimension`] where they cannot be
/// allocated: `vec!` would panic or abort.
pub(crate) fn try_zeros<S>(len: usize) -> Result<Vec<S>, SolverError>
where
    S: FiniteScalar + MetricScalar,
{
    let mut zeros = Vec::new();
    zeros
        .try_reserve_exact(len)
        .map_err(|_| bad_size(Input::Workspace, Fault::TooLarge))?;
    zeros.resize(len, S::zero());
    Ok(zeros)
}

/// Reusable single-scratch workspace for the typed solve entrypoint.
///
/// Holds three vectors of length `variables`, allocated at construction and
/// reused via [`reset_for_entry`](Self::reset_for_entry): the gradient, and the
/// point and gradient at which the test of `converged` tries one variable. The
/// candidate iterate is computed with scalar temporaries and written into `x` in
/// place, so there is no per-iteration allocation (C4).
///
/// The first solve that checks `Q`'s symmetry or semidefiniteness (see
/// [`solve_box`](crate::solve::solve_box)) allocates `n²` values more, before
/// its first iteration, and the workspace keeps them.
#[derive(Clone, Debug)]
pub struct BoxWorkspace<S> {
    gradient: DenseVector<S>,
    trial: DenseVector<S>,
    trial_gradient: DenseVector<S>,
    /// The step of each variable, written under `Step::PerVariable` only.
    steps: Vec<S>,
    convexity: Vec<S>,
}

impl<S: FiniteScalar + MetricScalar> BoxWorkspace<S> {
    /// Allocate scratch for a problem with `variables` variables.
    ///
    /// # Errors
    /// [`SolverError::InvalidDimension`] when `variables == 0`, or when that
    /// much cannot be allocated.
    pub fn new(variables: usize) -> Result<Self, SolverError> {
        if variables == 0 {
            return Err(bad_size(Input::Variables, Fault::NotPositive));
        }
        let gradient = DenseVector::from_vec(try_zeros(variables)?)?;
        let trial = DenseVector::from_vec(try_zeros(variables)?)?;
        let trial_gradient = DenseVector::from_vec(try_zeros(variables)?)?;
        Ok(Self {
            gradient,
            trial,
            trial_gradient,
            steps: try_zeros(variables)?,
            convexity: Vec::new(),
        })
    }

    /// The number of variables this workspace was built for.
    #[must_use]
    pub fn variables(&self) -> usize {
        self.gradient.len()
    }

    /// Reset scratch for a fresh solve (overwrite-on-use; no allocation).
    pub fn reset_for_entry(&mut self) {
        if let Some(slice) = self.gradient.as_contiguous_mut() {
            for v in slice.iter_mut() {
                *v = S::zero();
            }
        }
    }

    /// Crate-internal mutable scratch access for the kernel oracle call.
    pub(crate) fn gradient_mut(&mut self) -> &mut DenseVector<S> {
        &mut self.gradient
    }

    /// The steps of [`Step::PerVariable`](loeres::Step), of length `n`.
    pub(crate) fn steps(&self) -> &[S] {
        &self.steps
    }

    pub(crate) fn steps_mut(&mut self) -> &mut [S] {
        &mut self.steps
    }

    /// Scratch for the convexity check: empty until a solve needs it.
    pub(crate) fn convexity_mut(&mut self) -> &mut Vec<S> {
        &mut self.convexity
    }

    /// Crate-internal scratch read access for the projected step.
    pub(crate) fn gradient(&self) -> &DenseVector<S> {
        &self.gradient
    }

    /// The gradient, and the two scratch vectors of the test of `converged`.
    pub(crate) fn test_buffers(&mut self) -> (&[S], &mut [S], &mut [S]) {
        (
            self.gradient.as_slice(),
            self.trial.as_mut_slice(),
            self.trial_gradient.as_mut_slice(),
        )
    }
}

/// How the kernel's finite invariant was discharged (RFC 016 §7, v0.14.1).
/// The states are named directly so the record never misencodes a trusted-away
/// scan as `FiniteCoverage::NotApplicable` (which RFC 012 reserves for
/// finite-incapable domains) nor as `Checked`, and never says `Scanned` of a
/// scan this solve did not run (RFC 078 §3.6). Trust evidence stays RFC 012's
/// `TrustedByCaller`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FiniteEvidence {
    /// This solve scanned everything its finite obligations cover.
    Scanned,
    /// This solve did not scan the model-owned data: matching RFC 015 evidence,
    /// cached or supplied, stood for that scan. Per-call inputs were still
    /// scanned. The evidence is what the caller recorded, which Loeres does not
    /// verify. Only `RespectBackendValidationState` produces this.
    Cached,
    /// The caller transferred responsibility for finiteness (RFC 012 evidence);
    /// the pre-loop finite scans for the asserted scope were skipped. The
    /// non-skippable hot-loop finiteness checks still ran.
    Trusted(TrustedByCaller),
    /// Reserved: non-finite values are impossible by the scalar's domain/type
    /// contract. Not produced by this `f64` / `FiniteScalar` kernel in v1.
    DomainInapplicable,
}

/// Typed solve outcome: the report a device would give, plus honest validation
/// evidence (RFC 016 §7, v0.14.1; RFC 082 §3.4).
///
/// `R` is [`loeres::BoxReport`] for a box solve and
/// [`loeres::ConstrainedReport`] for a constrained one.
#[derive(Clone, Copy, Debug)]
pub struct ClusterRecord<R> {
    report: R,
    checked_scope: ValidationScope,
    finite: FiniteEvidence,
}

impl<R> ClusterRecord<R> {
    pub(crate) const fn new(
        report: R,
        checked_scope: ValidationScope,
        finite: FiniteEvidence,
    ) -> Self {
        Self {
            report,
            checked_scope,
            finite,
        }
    }

    /// The solve's report.
    #[must_use]
    pub const fn report(&self) -> &R {
        &self.report
    }

    /// The scopes verified directly or discharged by cached evidence: always
    /// `PROBLEM_CONFIG` (the structural checks always run), and `FINITE` only
    /// when finiteness was discharged by scans or cached evidence rather than by
    /// caller trust.
    #[must_use]
    pub const fn checked_scope(&self) -> ValidationScope {
        self.checked_scope
    }

    /// How the finite invariant was discharged. Caller trust lives inside it as
    /// RFC 012's `TrustedByCaller`, so there is no parallel trust model.
    #[must_use]
    pub const fn finite(&self) -> FiniteEvidence {
        self.finite
    }
}

#[cfg(test)]
mod tests;
