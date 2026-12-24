//! Validation state and trusted-input vocabulary (RFC 012).
//!
//! Core, allocation-free vocabulary describing *what input validation has been
//! performed*. RFC 012 owns only the representation: it runs no scans and
//! changes no solver signature. Backends remain the actual validators
//! (`loeres-backend-std::*::validate_finite`, the `loeres-device` inline
//! pre-iteration checks) and record their outcome here.
//!
//! Structural validity — dimensions, sparse coordinate bounds, duplicate
//! rejection — is a construction precondition owned by the storage constructors
//! (RFC 004 / RFC 007) and is **not** represented here. These types cover the
//! remaining runtime / semantic checks.

/// A compact set of validation coverage dimensions.
///
/// A `repr(transparent)` newtype over `u8`, one bit per dimension. Structural
/// dimensions / bounds are construction-owned and are not bits here.
///
/// `Debug` prints the names of the bits, so that a refusal says which check is
/// missing.
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ValidationScope(u8);

impl ValidationScope {
    /// The empty scope (no dimensions covered).
    pub const EMPTY: Self = Self(0);
    /// Finite-value coverage.
    pub const FINITE: Self = Self(0b0000_0001);
    /// Problem / config pairing coverage.
    pub const PROBLEM_CONFIG: Self = Self(0b0000_0010);
    /// Solver-family pre-loop invariant coverage.
    pub const PRELOOP: Self = Self(0b0000_0100);
    /// `Q` symmetry coverage (RFC 058 S2).
    pub const SYMMETRY: Self = Self(0b0000_1000);
    /// `Q` positive-semidefiniteness coverage (RFC 061 S3).
    pub const POSITIVE_SEMIDEFINITE: Self = Self(0b0001_0000);
    /// All validation dimensions **known to this release** — composed from the
    /// current bits, not a forever-complete claim. Later RFCs that add a
    /// dimension redefine `ALL` for their release.
    pub const ALL: Self = Self(
        Self::FINITE.0
            | Self::PROBLEM_CONFIG.0
            | Self::PRELOOP.0
            | Self::SYMMETRY.0
            | Self::POSITIVE_SEMIDEFINITE.0,
    );

    /// The empty scope.
    pub const fn empty() -> Self {
        Self::EMPTY
    }

    /// Whether `self` contains every bit in `other`.
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// The union of two scopes.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The intersection of two scopes.
    pub const fn intersect(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}

impl core::fmt::Debug for ValidationScope {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        const NAMES: [(ValidationScope, &str); 5] = [
            (ValidationScope::FINITE, "FINITE"),
            (ValidationScope::PROBLEM_CONFIG, "PROBLEM_CONFIG"),
            (ValidationScope::PRELOOP, "PRELOOP"),
            (ValidationScope::SYMMETRY, "SYMMETRY"),
            (
                ValidationScope::POSITIVE_SEMIDEFINITE,
                "POSITIVE_SEMIDEFINITE",
            ),
        ];
        f.write_str("ValidationScope(")?;
        let mut separator = "";
        for (bit, name) in NAMES {
            if self.contains(bit) {
                f.write_str(separator)?;
                f.write_str(name)?;
                separator = " | ";
            }
        }
        if separator.is_empty() {
            f.write_str("EMPTY")?;
        }
        f.write_str(")")
    }
}

impl core::ops::BitOr for ValidationScope {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl core::ops::BitAnd for ValidationScope {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        self.intersect(rhs)
    }
}

/// Whether a finite-value scan was performed or was not applicable.
///
/// `NotApplicable` is permitted only when the scalar/domain is explicitly
/// non-finite-incapable by its type/domain contract — never merely because a
/// `FiniteScalar` impl is absent (that is an unavailable capability, which must
/// be rejected rather than recorded as `NotApplicable`).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum FiniteCoverage {
    /// A finite scan ran (`S: FiniteScalar`) and passed.
    Checked,
    /// Non-finite values are impossible by the scalar's domain / type contract.
    NotApplicable,
}

/// Whether a `Q`-symmetry check ran or was not applicable (RFC 058 S2).
///
/// `NotApplicable` is permitted only when `Q` came from a source that cannot
/// represent asymmetry by construction (e.g. a diagonal built from a single
/// per-coordinate vector) — the same honesty [`FiniteCoverage::NotApplicable`]
/// already provides for a scalar whose domain excludes non-finite values.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SymmetryCoverage {
    /// A symmetry check ran (via [`crate::access::require_symmetric`]) and
    /// passed.
    Checked,
    /// Asymmetry is unrepresentable by construction for this `Q`.
    NotApplicable,
}

/// Whether a positive-semidefiniteness check of `Q` ran or was not applicable
/// (RFC 078 §3.3).
///
/// Nothing recorded is `None` in
/// [`ValidationCoverage::positive_semidefinite`], not either of these.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SemidefinitenessCoverage {
    /// A semidefiniteness check ran
    /// ([`require_positive_semidefinite`](crate::access::require_positive_semidefinite),
    /// or its fixed-point form) and passed.
    Checked,
    /// This `Q` cannot fail to be positive semidefinite, by construction: a
    /// diagonal with non-negative entries, for example.
    NotApplicable,
}

/// The kind of trusted responsibility transfer.
///
/// `#[non_exhaustive]` so later RFCs (e.g. RFC 008 pipeline trust) can add
/// categories without a breaking change.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TrustKind {
    /// The caller explicitly assumed responsibility for the asserted scope.
    CallerAssertion,
}

/// A compact numeric audit token for a trusted assertion.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct TrustToken(u32);

impl TrustToken {
    /// Wrap an audit token value.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// The token value.
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// What invariant coverage a [`ValidationState::Validated`] recorded.
///
/// A *recording* descriptor, not a proof: construct it only after the owning
/// backend / solver has actually run the relevant checks, or when an invariant
/// is explicitly not applicable.
///
/// Coherent by construction: every `ValidationCoverage` addresses finite
/// coverage (via [`finite`](ValidationCoverage::finite)), so [`new`] normalizes
/// the scope to always include [`ValidationScope::FINITE`]; the scope bit and
/// the `finite` field can never contradict. [`with_symmetry`] and
/// [`with_positive_semidefinite`] hold the same invariant for
/// [`ValidationScope::SYMMETRY`] (RFC 058 S2) and
/// [`ValidationScope::POSITIVE_SEMIDEFINITE`] (RFC 078 §3.3). Fields are
/// private so the invariant cannot be bypassed by a struct literal — read via
/// the accessors.
///
/// [`new`]: ValidationCoverage::new
/// [`with_symmetry`]: ValidationCoverage::with_symmetry
/// [`with_positive_semidefinite`]: ValidationCoverage::with_positive_semidefinite
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ValidationCoverage {
    scope: ValidationScope,
    finite: FiniteCoverage,
    symmetry: Option<SymmetryCoverage>,
    positive_semidefinite: Option<SemidefinitenessCoverage>,
}

impl ValidationCoverage {
    /// Record coverage. Callers construct this only after the relevant checks
    /// have actually run, or when the invariant is explicitly not applicable.
    ///
    /// `scope` is normalized to include [`ValidationScope::FINITE`] (finite is
    /// always addressed — by `finite`) and to **exclude**
    /// [`ValidationScope::SYMMETRY`] and
    /// [`ValidationScope::POSITIVE_SEMIDEFINITE`] regardless of what `scope`
    /// carries, [`ValidationScope::ALL`] included: a `new` call alone has no
    /// check behind either bit, and records nothing about either property. A
    /// check that ran, or a property that holds by construction, is recorded
    /// with [`with_symmetry`] or [`with_positive_semidefinite`].
    ///
    /// [`with_symmetry`]: ValidationCoverage::with_symmetry
    /// [`with_positive_semidefinite`]: ValidationCoverage::with_positive_semidefinite
    pub const fn new(scope: ValidationScope, finite: FiniteCoverage) -> Self {
        let scope = scope.union(ValidationScope::FINITE);
        let unchecked = ValidationScope::SYMMETRY.union(ValidationScope::POSITIVE_SEMIDEFINITE);
        Self {
            scope: ValidationScope(scope.0 & !unchecked.0),
            finite,
            symmetry: None,
            positive_semidefinite: None,
        }
    }

    /// Record symmetry coverage.
    ///
    /// `Checked` normalizes the scope to include [`ValidationScope::SYMMETRY`];
    /// `NotApplicable` normalizes it to exclude that bit, so the scope bit and
    /// the `symmetry` field can never contradict, the same way `new` holds for
    /// `finite`.
    #[must_use]
    pub const fn with_symmetry(self, symmetry: SymmetryCoverage) -> Self {
        let scope = match symmetry {
            SymmetryCoverage::Checked => self.scope.union(ValidationScope::SYMMETRY),
            SymmetryCoverage::NotApplicable => {
                ValidationScope(self.scope.0 & !ValidationScope::SYMMETRY.0)
            }
        };
        Self {
            scope,
            symmetry: Some(symmetry),
            ..self
        }
    }

    /// Record positive-semidefiniteness coverage.
    ///
    /// `Checked` normalizes the scope to include
    /// [`ValidationScope::POSITIVE_SEMIDEFINITE`]; `NotApplicable` normalizes
    /// it to exclude that bit.
    ///
    /// The check means something only for a symmetric `Q`, and does not test
    /// that itself: record [`with_symmetry`](Self::with_symmetry) as well.
    #[must_use]
    pub const fn with_positive_semidefinite(self, value: SemidefinitenessCoverage) -> Self {
        let scope = match value {
            SemidefinitenessCoverage::Checked => {
                self.scope.union(ValidationScope::POSITIVE_SEMIDEFINITE)
            }
            SemidefinitenessCoverage::NotApplicable => {
                ValidationScope(self.scope.0 & !ValidationScope::POSITIVE_SEMIDEFINITE.0)
            }
        };
        Self {
            scope,
            positive_semidefinite: Some(value),
            ..self
        }
    }

    /// The coverage scope (always includes [`ValidationScope::FINITE`]).
    pub const fn scope(self) -> ValidationScope {
        self.scope
    }

    /// How the finite invariant was addressed.
    pub const fn finite(self) -> FiniteCoverage {
        self.finite
    }

    /// How the symmetry invariant was addressed, or `None` if nothing was
    /// recorded.
    pub const fn symmetry(self) -> Option<SymmetryCoverage> {
        self.symmetry
    }

    /// How positive semidefiniteness was addressed, or `None` if nothing was
    /// recorded.
    pub const fn positive_semidefinite(self) -> Option<SemidefinitenessCoverage> {
        self.positive_semidefinite
    }
}

/// Evidence that the caller assumed responsibility for a coverage scope.
///
/// Responsibility transfer is visible in the asserted `scope`; it is not a
/// correctness proof.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct TrustedByCaller {
    /// The coverage scope the caller asserts responsibility for.
    pub scope: ValidationScope,
    /// The kind of trust.
    pub kind: TrustKind,
    /// A compact audit token.
    pub token: TrustToken,
    /// An optional static label.
    pub label: Option<&'static str>,
}

impl TrustedByCaller {
    /// A caller-assertion trust over `scope`, with `token` and optional `label`.
    pub const fn caller_assertion(
        scope: ValidationScope,
        token: TrustToken,
        label: Option<&'static str>,
    ) -> Self {
        Self {
            scope,
            kind: TrustKind::CallerAssertion,
            token,
            label,
        }
    }
}

/// The validation state of an input at a solve boundary.
///
/// Structural validity is a construction precondition (RFC 004 / RFC 007) and
/// is not a state here; these categories cover the remaining runtime / semantic
/// checks and responsibility transfer.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ValidationState {
    /// The remaining runtime / semantic checks have not been performed.
    Unvalidated,
    /// Loeres checked the applicable remaining invariants.
    Validated(ValidationCoverage),
    /// The caller assumed responsibility for a coverage scope.
    Trusted(TrustedByCaller),
}

#[cfg(test)]
mod tests;
