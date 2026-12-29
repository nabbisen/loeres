//! Tests for RFC 002 storage-agnostic access contracts.
//!
//! Validates the design specification (RFC 002 §6.2) and the implementation
//! decisions A1 (exact-size row-major views) and B1 (per-axis 2-D bounds).

mod psd;

/// The mismatch an operation is expected to report.
fn mismatch(input: Input, extent: Extent, expected: u32, actual: u32) -> SolverError {
    SolverError::DimensionMismatch {
        input,
        extent,
        expected,
        actual,
    }
}

use crate::access::{
    ContiguousMatrixAccess, ContiguousVectorAccess, ContiguousVectorAccessMut, MatrixAccess,
    MatrixAccessMut, MatrixView, MatrixViewMut, VectorAccess, VectorAccessMut, VectorView,
    VectorViewMut, require_positive_semidefinite, require_symmetric,
};
use crate::dimension::{Dim2, DimensionKind};
use crate::error::SolverError;
use crate::error::{Extent, Fault, Input, InputFault};

/// RFC 081 §7: what the symmetry check refuses, at the first entry that does
/// not match its mirror.
fn not_symmetric(row: usize, column: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::NotSymmetric);
    SolverError::InvalidInput(fault.at_entry(row, column))
}

/// RFC 081 §7: what a semidefiniteness check refuses.
fn not_semidefinite() -> SolverError {
    SolverError::InvalidInput(InputFault::new(
        Input::Matrix,
        Fault::NotPositiveSemidefinite,
    ))
}

/// RFC 081 Amendment 3: the refusal of a diagonal entry below zero.
fn negative_diagonal(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::NotPositiveSemidefinite);
    SolverError::InvalidInput(fault.at_entry(index, index))
}

/// RFC 082 §3.5, rule 3: the refusal of an index the vector does not have.
fn no_element(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Vector, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_element(index))
}

/// RFC 082 §3.5, rule 3: the refusal of an entry the matrix does not have,
/// with the coordinates asked for.
fn no_entry(row: usize, column: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_entry(row, column))
}

// ---------------------------------------------------------------------------
// Vector views
// ---------------------------------------------------------------------------

#[test]
fn vector_view_valid_access() {
    let data = [1.0_f64, 2.0, 3.0];
    let v = VectorView::from_slice(&data);
    assert_eq!(v.len(), 3);
    assert_eq!(v.get(0), Ok(1.0));
    assert_eq!(v.get(2), Ok(3.0));
    assert_eq!(v.as_slice(), &data);
}

#[test]
fn vector_view_dimension_kind_is_dynamic() {
    let data = [0.0_f64; 4];
    let v = VectorView::from_slice(&data);
    assert_eq!(v.dimension_kind(), DimensionKind::Dynamic);
}

#[test]
fn vector_view_index_out_of_bounds_is_invalid_input() {
    let data = [1.0_f64, 2.0, 3.0];
    let v = VectorView::from_slice(&data);
    assert_eq!(v.get(3), Err(no_element(3)));
    assert_eq!(v.get(10), Err(no_element(10)));
}

#[test]
fn vector_view_as_contiguous_returns_backing() {
    let data = [4.0_f64, 5.0, 6.0];
    let v = VectorView::from_slice(&data);
    assert_eq!(v.as_contiguous(), Some(&data[..]));
}

#[test]
fn vector_view_mut_set_then_get() {
    let mut data = [1.0_f64, 2.0, 3.0];
    let mut v = VectorViewMut::from_slice_mut(&mut data);
    assert_eq!(v.set(1, 9.0), Ok(()));
    assert_eq!(v.get(1), Ok(9.0));
}

#[test]
fn vector_view_mut_set_out_of_bounds() {
    let mut data = [1.0_f64, 2.0];
    let mut v = VectorViewMut::from_slice_mut(&mut data);
    assert_eq!(v.set(5, 0.0), Err(no_element(5)));
}

#[test]
fn vector_view_mut_contiguous_mut_allows_mutation() {
    let mut data = [1.0_f64, 2.0, 3.0];
    let mut v = VectorViewMut::from_slice_mut(&mut data);
    let slice = v.as_contiguous_mut().expect("contiguous");
    slice[0] = 7.0;
    assert_eq!(v.get(0), Ok(7.0));
}

#[test]
fn vector_view_no_panic_on_invalid_index() {
    let data = [1.0_f64];
    let v = VectorView::from_slice(&data);
    // Returns an error rather than panicking; reaching the assert proves it.
    assert!(v.get(usize::MAX).is_err());
}

#[cfg(target_pointer_width = "64")]
#[test]
fn vector_index_exceeding_u32_is_not_truncated() {
    // An index larger than u32::MAX is out of range like any other, and is
    // left out of the payload, never wrapped (RFC 002 §5.1, patch B4).
    let data = [1.0_f64, 2.0, 3.0];
    let v = VectorView::from_slice(&data);
    let oversized = (u32::MAX as usize) + 1;
    assert_eq!(
        v.get(oversized),
        Err(SolverError::InvalidInput(InputFault::new(
            Input::Vector,
            Fault::IndexOutOfRange
        )))
    );
}

// ---------------------------------------------------------------------------
// Matrix views — construction (A1: exact size)
// ---------------------------------------------------------------------------

#[test]
fn matrix_view_valid_row_major_access() {
    // 2x3 row-major: [[1,2,3],[4,5,6]]
    let data = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    assert_eq!(m.dims(), Dim2::new(2, 3));
    assert_eq!(m.get(0, 0), Ok(1.0));
    assert_eq!(m.get(0, 2), Ok(3.0));
    assert_eq!(m.get(1, 0), Ok(4.0));
    assert_eq!(m.get(1, 2), Ok(6.0));
}

#[test]
fn matrix_view_dimension_kind_is_dynamic() {
    let data = [0.0_f64; 6];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    assert_eq!(m.dimension_kind(), DimensionKind::Dynamic);
}

#[test]
fn matrix_view_construction_rejects_too_small_slice() {
    let data = [1.0_f64; 5]; // needs 6
    assert_eq!(
        MatrixView::from_row_major(&data, 2, 3).unwrap_err(),
        mismatch(Input::Matrix, Extent::Length, 6, 5)
    );
}

#[test]
fn matrix_view_construction_rejects_too_large_slice() {
    // A1: an oversized backing is rejected, not silently treated as a prefix.
    let data = [1.0_f64; 7]; // needs 6
    assert_eq!(
        MatrixView::from_row_major(&data, 2, 3).unwrap_err(),
        mismatch(Input::Matrix, Extent::Length, 6, 7)
    );
}

#[test]
fn matrix_view_construction_rejects_dimension_overflow() {
    // rows * cols overflows usize -> InvalidDimension, checked before any
    // indexing or slicing. Backing slice content is irrelevant.
    let data = [1.0_f64; 1];
    assert_eq!(
        MatrixView::from_row_major(&data, usize::MAX, 2).unwrap_err(),
        SolverError::InvalidDimension(InputFault::new(Input::Matrix, Fault::TooLarge))
    );
}

#[test]
fn matrix_view_accepts_exact_size() {
    let data = [1.0_f64; 6];
    assert!(MatrixView::from_row_major(&data, 2, 3).is_ok());
    assert!(MatrixView::from_row_major(&data, 3, 2).is_ok());
    assert!(MatrixView::from_row_major(&data, 6, 1).is_ok());
}

// ---------------------------------------------------------------------------
// Matrix views — bounds (B1: per-axis)
// ---------------------------------------------------------------------------

#[test]
fn matrix_view_row_out_of_range_is_invalid_input() {
    let data = [1.0_f64; 6];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    assert_eq!(m.get(2, 0), Err(no_entry(2, 0)));
}

#[test]
fn matrix_view_col_out_of_range_is_invalid_input() {
    let data = [1.0_f64; 6];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    assert_eq!(m.get(0, 3), Err(no_entry(0, 3)));
}

#[test]
fn matrix_view_both_out_of_range_gives_both_coordinates() {
    let data = [1.0_f64; 6];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    // row=5 (bound 2) and col=9 (bound 3) are both out of range.
    assert_eq!(m.get(5, 9), Err(no_entry(5, 9)));
}

#[test]
fn matrix_view_payload_gives_the_coordinates_asked_for() {
    // On a square matrix a row and a column violation used to read the same.
    let data = [1.0_f64; 4];
    let m = MatrixView::from_row_major(&data, 2, 2).expect("valid");
    let row_violation = m.get(5, 0);
    let col_violation = m.get(0, 5);
    assert_eq!(row_violation, Err(no_entry(5, 0)));
    assert_eq!(col_violation, Err(no_entry(0, 5)));
}

#[test]
fn matrix_view_no_linearized_index_overflow() {
    // An extreme row coordinate is caught by the per-axis check before any
    // row*cols+col arithmetic, so there is no overflow and no panic.
    let data = [1.0_f64; 6];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    assert!(m.get(usize::MAX, 0).is_err());
}

// ---------------------------------------------------------------------------
// Matrix views — mutation + fast path
// ---------------------------------------------------------------------------

#[test]
fn matrix_view_mut_set_then_get() {
    let mut data = [0.0_f64; 6];
    let mut m = MatrixViewMut::from_row_major_mut(&mut data, 2, 3).expect("valid");
    assert_eq!(m.set(1, 2, 42.0), Ok(()));
    assert_eq!(m.get(1, 2), Ok(42.0));
}

#[test]
fn matrix_view_mut_set_out_of_bounds() {
    let mut data = [0.0_f64; 6];
    let mut m = MatrixViewMut::from_row_major_mut(&mut data, 2, 3).expect("valid");
    assert_eq!(m.set(2, 0, 1.0), Err(no_entry(2, 0)));
}

#[test]
fn matrix_view_as_row_major_has_product_length() {
    let data = [1.0_f64; 6];
    let m = MatrixView::from_row_major(&data, 2, 3).expect("valid");
    let flat = m.as_row_major().expect("contiguous");
    assert_eq!(flat.len(), 2 * 3);
    assert_eq!(flat, &data[..]);
}

#[test]
fn matrix_view_mut_as_row_major_has_product_length() {
    let mut data = [1.0_f64; 6];
    let m = MatrixViewMut::from_row_major_mut(&mut data, 3, 2).expect("valid");
    assert_eq!(m.as_row_major().expect("contiguous").len(), 3 * 2);
}

// ---------------------------------------------------------------------------
// Contiguous fast path: Some on core views, graceful None fallback
// ---------------------------------------------------------------------------

/// A non-contiguous vector that still satisfies [`VectorAccess`]; its
/// `as_contiguous` returns `None`, exercising the kernel fallback path.
struct NonContiguousVec<'a> {
    data: &'a [f64],
}

impl VectorAccess for NonContiguousVec<'_> {
    type Scalar = f64;
    fn len(&self) -> usize {
        self.data.len()
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, index: usize) -> Result<f64, SolverError> {
        match self.data.get(index) {
            Some(&v) => Ok(v),
            None => Err(no_element(index)),
        }
    }
}

impl ContiguousVectorAccess for NonContiguousVec<'_> {
    fn as_contiguous(&self) -> Option<&[f64]> {
        None
    }
}

/// Kernel-style sum: fast branch-free loop when contiguous, fallible
/// per-element access otherwise.
fn sum<V: ContiguousVectorAccess<Scalar = f64>>(v: &V) -> Result<f64, SolverError> {
    match v.as_contiguous() {
        Some(slice) => Ok(slice.iter().copied().sum()),
        None => {
            let mut acc = 0.0;
            for i in 0..v.len() {
                acc += v.get(i)?;
            }
            Ok(acc)
        }
    }
}

#[test]
fn contiguous_fast_path_and_fallback_agree() {
    let data = [1.0_f64, 2.0, 3.0, 4.0];
    let fast = VectorView::from_slice(&data);
    let slow = NonContiguousVec { data: &data };
    assert!(fast.as_contiguous().is_some());
    assert!(slow.as_contiguous().is_none());
    assert_eq!(sum(&fast), Ok(10.0));
    assert_eq!(sum(&slow), Ok(10.0));
}

// ---------------------------------------------------------------------------
// Zero-extent views: the canonical m = 0 representation for RFC 027's
// LinearInequalities (RFC 027 §0.2.2). A problem with no inequality
// constraints supplies a MatrixView / VectorView over an empty slice; this
// pins that both construct and report zero extent rather than erroring or
// panicking.
// ---------------------------------------------------------------------------

#[test]
fn a_zero_row_matrix_view_over_an_empty_slice_constructs_and_reports_zero_extent() {
    let empty: [f64; 0] = [];
    let v = MatrixView::from_row_major(&empty, 0, 2).expect("0x2 is a valid empty shape");
    assert_eq!(v.dims(), Dim2::new(0, 2));

    let v = MatrixView::from_row_major(&empty, 0, 0).expect("0x0 is a valid empty shape");
    assert_eq!(v.dims(), Dim2::new(0, 0));
}

#[test]
fn a_zero_length_vector_view_over_an_empty_slice_constructs_and_reports_zero_extent() {
    let empty: [f64; 0] = [];
    let v = VectorView::from_slice(&empty);
    assert_eq!(v.len(), 0);
}

// ---------------------------------------------------------------------------
// `require_symmetric` (RFC 058 S2)
// ---------------------------------------------------------------------------

#[test]
fn require_symmetric_accepts_a_symmetric_matrix() {
    let q = [2.0_f64, 1.0, 1.0, 3.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    assert_eq!(require_symmetric(&v), Ok(()));
}

#[test]
fn require_symmetric_refuses_an_asymmetric_matrix() {
    let q = [2.0_f64, 1.0, 5.0, 3.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    assert_eq!(require_symmetric(&v), Err(not_symmetric(0, 1)));
}

#[test]
fn require_symmetric_accepts_a_diagonal_matrix() {
    // A diagonal matrix is symmetric regardless of its diagonal values.
    let q = [5.0_f64, 0.0, 0.0, -3.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    assert_eq!(require_symmetric(&v), Ok(()));
}

#[test]
fn require_symmetric_refuses_a_non_square_matrix() {
    let q = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let v = MatrixView::from_row_major(&q, 2, 3).unwrap();
    assert_eq!(
        require_symmetric(&v),
        Err(SolverError::InvalidDimension(InputFault::new(
            Input::Matrix,
            Fault::NotSquare
        )))
    );
}

#[test]
fn require_symmetric_accepts_a_zero_extent_matrix() {
    let empty: [f64; 0] = [];
    let v = MatrixView::from_row_major(&empty, 0, 0).unwrap();
    assert_eq!(require_symmetric(&v), Ok(()));
}

// ---------------------------------------------------------------------------
// `require_positive_semidefinite` (RFC 061 S1)
// ---------------------------------------------------------------------------

#[test]
fn require_positive_semidefinite_proof_1_accepts_the_singular_discriminator() {
    // Q = [[1,1],[1,1]]: eigenvalues 2 and 0, PSD and singular (RFC 061
    // Amendment 1 A1.2). LDLᵗ pivots are d1 = 1, d2 = 1 - (1/1)*1 = 0
    // exactly -- the discriminator between definiteness and
    // semidefiniteness.
    let q = [1.0_f64, 1.0, 1.0, 1.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    let mut ws = [0.0_f64; 4];
    assert_eq!(require_positive_semidefinite(&v, &mut ws), Ok(()));

    // A strict `> 0` pivot test would reject it: the second pivot is
    // exactly 0, and `0.0 <= 0.0` (what a strict test's rejection branch
    // would see) holds.
    let d2 = 1.0_f64 - (1.0_f64 / 1.0_f64) * 1.0_f64;
    assert_eq!(d2, 0.0);
    assert!(
        d2 <= 0.0,
        "a strict positivity test would wrongly reject this singular PSD matrix"
    );
}

#[test]
fn require_positive_semidefinite_proof_2_refuses_the_indefinite_case() {
    // Q = [[1,2],[2,1]]: eigenvalues 3 and -1. LDLᵗ pivots d1=1, d2=1-2*2=-3.
    let q = [1.0_f64, 2.0, 2.0, 1.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    let mut ws = [0.0_f64; 4];
    assert_eq!(
        require_positive_semidefinite(&v, &mut ws),
        Err(not_semidefinite())
    );
}

#[test]
fn require_positive_semidefinite_refuses_a_zero_diagonal_with_a_nonzero_off_diagonal() {
    // Q = [[0,1],[1,0]]: both diagonals exactly zero, so `max_diag` and the
    // tolerance are both exactly zero too, and the lone off-diagonal entry
    // is nonzero -- the row-bound check this function's doc comment
    // describes (`aₖⱼ² ≤ tolerance · maxᵢ|Qᵢᵢ|`, here `1 ≤ 0`) is what
    // catches this, not `checked_div`'s zero-denominator guard: a PSD
    // matrix's diagonal can never be negative or force a nonzero neighbor
    // (x = e₀ gives x^T Q x = 0, consistent; but the 2x2 principal minor
    // `Q₀₀Q₁₁ - Q₀₁² = -1 < 0` proves indefiniteness directly).
    let q = [0.0_f64, 1.0, 1.0, 0.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    let mut ws = [0.0_f64; 4];
    assert_eq!(
        require_positive_semidefinite(&v, &mut ws),
        Err(not_semidefinite())
    );
}

#[test]
fn require_positive_semidefinite_proof_3_is_instantiable_over_f32_not_advanced_numerical() {
    // `f32` does not implement `AdvancedNumericalScalar`, so this compiling is
    // RFC 061 §3's central claim asserted by the type system: the check needs
    // no square root. The bound is `FloatScalar` since RFC 077 §4.4; `Q32` has
    // `require_positive_semidefinite_fixed`, tested beside it.
    let q = [1.0_f32, 1.0, 1.0, 1.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    let mut ws = [0.0_f32; 4];
    assert_eq!(require_positive_semidefinite(&v, &mut ws), Ok(()));

    let qi = [1.0_f32, 2.0, 2.0, 1.0];
    let vi = MatrixView::from_row_major(&qi, 2, 2).unwrap();
    let mut wsi = [0.0_f32; 4];
    assert_eq!(
        require_positive_semidefinite(&vi, &mut wsi),
        Err(not_semidefinite())
    );
}

#[test]
fn require_positive_semidefinite_proof_4_workspace_boundary_is_pinned_both_sides() {
    let q = [1.0_f64, 1.0, 1.0, 1.0];
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();

    let mut too_small = [0.0_f64; 3];
    assert_eq!(
        require_positive_semidefinite(&v, &mut too_small),
        Err(SolverError::WorkspaceTooSmall)
    );

    let mut exact = [0.0_f64; 4];
    assert_eq!(require_positive_semidefinite(&v, &mut exact), Ok(()));
}

#[test]
fn require_positive_semidefinite_refuses_a_non_square_matrix() {
    let q = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    let v = MatrixView::from_row_major(&q, 2, 3).unwrap();
    let mut ws = [0.0_f64; 36];
    assert_eq!(
        require_positive_semidefinite(&v, &mut ws),
        Err(SolverError::InvalidDimension(InputFault::new(
            Input::Matrix,
            Fault::NotSquare
        )))
    );
}

#[test]
fn require_positive_semidefinite_accepts_a_zero_extent_matrix() {
    let empty: [f64; 0] = [];
    let v = MatrixView::from_row_major(&empty, 0, 0).unwrap();
    let mut ws: [f64; 0] = [];
    assert_eq!(require_positive_semidefinite(&v, &mut ws), Ok(()));
}

#[test]
fn require_positive_semidefinite_proof_7_verdict_is_invariant_to_the_units_q_is_written_in() {
    let psd = [1.0_f64, 1.0, 1.0, 1.0];
    let psd_scaled = [1000.0_f64, 1000.0, 1000.0, 1000.0];
    let indefinite = [1.0_f64, 2.0, 2.0, 1.0];
    let indefinite_scaled = [1000.0_f64, 2000.0, 2000.0, 1000.0];

    for q in [psd, psd_scaled] {
        let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
        let mut ws = [0.0_f64; 4];
        assert_eq!(require_positive_semidefinite(&v, &mut ws), Ok(()), "{q:?}");
    }
    for q in [indefinite, indefinite_scaled] {
        let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
        let mut ws = [0.0_f64; 4];
        assert_eq!(
            require_positive_semidefinite(&v, &mut ws),
            Err(not_semidefinite()),
            "{q:?}"
        );
    }
}

#[test]
fn require_positive_semidefinite_proof_7b_randomized_differential_test() {
    // RFC 061 Amendment 2 A2.6: the tolerance in S2 rests on a scaling
    // argument plus eight matrices in the RFC's own measurement table; its
    // absence is why that defect reached a frozen RFC. This constructs,
    // over many seeds, dimensions and rank deficiencies, singular PSD
    // matrices (via Q = A*Aᵗ, rank < n) that must all be accepted, and
    // indefinite matrices (the same construction with one diagonal entry
    // forced negative -- provable without an eigendecomposition, since a
    // PSD matrix's diagonal can never be negative: x = eᵢ gives
    // xᵗQx = Qᵢᵢ) that must all be refused.
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    const SEEDS: usize = 500;
    let mut accepted_singular_psd = 0usize;
    let mut refused_indefinite = 0usize;

    for seed in 0..SEEDS {
        let n = 2 + (seed % 5); // dimensions 2..=6
        let rank = (1 + seed % (n - 1).max(1)).clamp(1, n - 1); // 1..n, strictly < n

        let mut a = vec![0.0_f64; n * rank];
        for v in a.iter_mut() {
            *v = next() * 4.0 - 2.0;
        }
        let mut q = vec![0.0_f64; n * n];
        for i in 0..n {
            for j in 0..n {
                let mut sum = 0.0_f64;
                for k in 0..rank {
                    sum += a[i * rank + k] * a[j * rank + k];
                }
                q[i * n + j] = sum;
            }
        }

        let v = MatrixView::from_row_major(&q, n, n).unwrap();
        let mut ws = vec![0.0_f64; n * n];
        match require_positive_semidefinite(&v, &mut ws) {
            Ok(()) => accepted_singular_psd += 1,
            Err(e) => panic!("seed {seed}: n={n} rank={rank}: singular PSD Q refused: {e:?}"),
        }

        let flip = seed % n;
        let kept = q[flip * n + flip];
        q[flip * n + flip] = -10.0 - next() * 5.0;
        let vi = MatrixView::from_row_major(&q, n, n).unwrap();
        let mut wsi = vec![0.0_f64; n * n];
        match require_positive_semidefinite(&vi, &mut wsi) {
            Err(e) if e == negative_diagonal(flip) => refused_indefinite += 1,
            other => panic!(
                "seed {seed}: n={n} rank={rank} flip={flip}: indefinite Q not refused as \
                 not positive semidefinite: {other:?}"
            ),
        }

        // Indefinite with every diagonal entry left alone, so that the
        // factorization decides: since RFC 081 Amendment 3 a diagonal entry
        // below zero is refused before it. The 2×2 minor of the first two
        // variables is negative.
        let mut crossed = q.clone();
        crossed[flip * n + flip] = kept;
        let off = crossed[0] + crossed[n + 1] + 1.0;
        crossed[1] = off;
        crossed[n] = off;
        let vc = MatrixView::from_row_major(&crossed, n, n).unwrap();
        assert_eq!(
            require_positive_semidefinite(&vc, &mut wsi),
            Err(not_semidefinite()),
            "seed {seed}: n={n} rank={rank}"
        );
    }

    assert_eq!(accepted_singular_psd, SEEDS);
    assert_eq!(refused_indefinite, SEEDS);
}

#[test]
fn require_positive_semidefinite_proof_7d_second_negative_family_reaches_the_row_bound_branch() {
    // RFC 061 Amendment 3 A3.3: proof 7b's indefinite family forces one
    // diagonal negative, and pivoting selects the largest diagonal **by
    // magnitude** first, so that entry is refused by the pivot predicate
    // directly — the row-bound branch (the near-zero-pivot path documented
    // in `require_positive_semidefinite`'s doc comment, under "A near-zero
    // pivot needs its row checked") is never entered by that family. This
    // second family forces it: `[[1,0,0],[0,0,δ],[0,δ,0]]`, eigenvalues
    // `1, +δ, -δ` — indefinite for any `δ > 0`, with the two zero diagonals
    // pivoted last, landing the verdict on the row-bound check against the
    // off-diagonal `δ`.
    //
    // Amendment 3 A3.2 documents this bound's limit as admitting
    // indefiniteness of order `√(n·ε)·maxᵢ|Qᵢᵢ|`, not the pivot
    // tolerance's tighter `n·ε·maxᵢ|Qᵢᵢ|`. The assertion below matches that
    // documented boundary rather than claiming perfection: refused above
    // it, accepted below it.
    const N: usize = 3;
    // Amendment 3 A3.2 / `matrix.rs:202` documents the order as
    // `√(n·ε)·max|Qᵢᵢ|`, not `√(n·ε·max|Qᵢᵢ|)` — architect review 149 N1:
    // the two coincide only at `max|Qᵢᵢ| = 1`, which is what this family
    // uses, so this test alone cannot tell them apart. The next test,
    // `proof_7e`, uses `max|Qᵢᵢ| != 1` to exercise the distinction.
    let crossover = (N as f64 * f64::EPSILON).sqrt() * 1.0_f64; // max|Qii| = 1

    let verdict_for = |delta: f64| -> bool {
        let q = [1.0_f64, 0.0, 0.0, 0.0, 0.0, delta, 0.0, delta, 0.0];
        let v = MatrixView::from_row_major(&q, N, N).unwrap();
        let mut ws = [0.0_f64; N * N];
        require_positive_semidefinite(&v, &mut ws) == Ok(())
    };

    // Well below the documented order: accepted (the row bound's admitted
    // false accept — measured and documented, not a defect).
    let well_below = crossover * 1e-6;
    assert!(
        verdict_for(well_below),
        "delta={well_below:e} is far inside the documented bound and must be accepted"
    );

    // Well above it: refused.
    let well_above = crossover * 1e6;
    assert!(
        !verdict_for(well_above),
        "delta={well_above:e} is far outside the documented bound and must be refused"
    );

    // Measure the actual crossover of the real implementation by binary
    // search, and report it: the boundary the doc comment now describes,
    // not assumed from the row-bound formula alone.
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64); // verdict_for(lo)=true, verdict_for(hi)=false
    assert!(verdict_for(lo));
    assert!(!verdict_for(hi));
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mid == lo || mid == hi {
            break;
        }
        if verdict_for(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    eprintln!(
        "proof 7d: measured crossover in [{lo:e}, {hi:e}]; documented order sqrt(n*eps*max|Qii|) = {crossover:e}"
    );
    // The measured crossover must be the same order of magnitude as the
    // documented bound (within roughly one decade), not an exact match —
    // the row-bound predicate's own floating-point evaluation of `delta *
    // delta` versus `tolerance` has its own rounding near the boundary.
    assert!(
        (lo / crossover) > 0.1 && (lo / crossover) < 10.0,
        "measured crossover {lo:e} is not within an order of magnitude of the documented {crossover:e}"
    );
}

#[test]
fn require_positive_semidefinite_proof_7e_the_row_bound_scales_with_max_qii_not_its_square_root() {
    // Architect review 149 N1: proof 7d's family has `max|Qii| = 1`, where
    // `√(n·ε)·max` and `√(n·ε·max)` are numerically identical, so that test
    // cannot distinguish the documented formula (Amendment 3 A3.2,
    // `matrix.rs:202`) from the wrong one a careless transcription would
    // write instead. This test scales the same family's lone nonzero
    // diagonal to `max = 10000`, where the two formulas differ by two
    // orders of magnitude, and measures which one the real crossover
    // actually tracks.
    const N: usize = 3;
    const MAX_QII: f64 = 10_000.0;
    let documented = (N as f64 * f64::EPSILON).sqrt() * MAX_QII; // √(n·ε)·max
    let wrong_formula = (N as f64 * f64::EPSILON * MAX_QII).sqrt(); // √(n·ε·max)
    assert!(
        (documented / wrong_formula) > 10.0,
        "the two formulas must differ by more than a decade for this test to tell them apart: \
         documented={documented:e}, wrong={wrong_formula:e}"
    );

    let verdict_for = |delta: f64| -> bool {
        let q = [MAX_QII, 0.0, 0.0, 0.0, 0.0, delta, 0.0, delta, 0.0];
        let v = MatrixView::from_row_major(&q, N, N).unwrap();
        let mut ws = [0.0_f64; N * N];
        require_positive_semidefinite(&v, &mut ws) == Ok(())
    };

    let (mut lo, mut hi) = (0.0_f64, MAX_QII); // verdict_for(lo)=true, verdict_for(hi)=false
    assert!(verdict_for(lo));
    assert!(!verdict_for(hi));
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mid == lo || mid == hi {
            break;
        }
        if verdict_for(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    eprintln!(
        "proof 7e: measured crossover in [{lo:e}, {hi:e}]; documented √(n·ε)·max = {documented:e}; \
         √(n·ε·max) = {wrong_formula:e}"
    );
    assert!(
        (lo / documented) > 0.1 && (lo / documented) < 10.0,
        "measured crossover {lo:e} is not within an order of magnitude of the documented {documented:e}"
    );
    assert!(
        (lo / wrong_formula) < 0.1 || (lo / wrong_formula) > 10.0,
        "measured crossover {lo:e} is within an order of magnitude of the formula the \
         documentation explicitly rejects ({wrong_formula:e}) — this test would not have caught \
         N1's transcription error"
    );
}

/// Natural-order (unpivoted) `LDLᵗ`, returning the most negative diagonal
/// pivot encountered. Test-only: the real `require_positive_semidefinite`
/// always pivots (RFC 061 Amendment 2 A2.3); this exists solely to prove
/// that pivoting is necessary, by constructing a case the unpivoted version
/// refuses and the pivoted, real implementation accepts.
fn unpivoted_min_pivot(q: &[f64], n: usize) -> f64 {
    let mut a = q.to_vec();
    let mut min_pivot = f64::INFINITY;
    for k in 0..n {
        let d = a[k * n + k];
        if d < min_pivot {
            min_pivot = d;
        }
        for i in (k + 1)..n {
            let numerator = a[i * n + k];
            if numerator == 0.0 || d == 0.0 {
                continue;
            }
            let l = numerator / d;
            for j in (k + 1)..n {
                a[i * n + j] -= l * a[k * n + j];
            }
        }
    }
    min_pivot
}

#[test]
fn require_positive_semidefinite_proof_7c_pivoting_changes_the_verdict() {
    // RFC 061 Amendment 2 A2.3: pivoting is necessary, not merely
    // preferred. Searches, over seeds at the n=10/rank=7 scale the RFC's
    // own measurement table used, for a singular PSD instance whose
    // unpivoted trailing pivot falls outside the tolerance while the real,
    // pivoted implementation accepts the identical matrix.
    let mut state: u64 = 0xD1B5_4A32_D192_ED03;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    const N: usize = 10;
    const RANK: usize = 7;

    let mut found = None;
    for attempt in 0..500 {
        let mut a = [0.0_f64; N * RANK];
        for v in a.iter_mut() {
            *v = next() * 4.0 - 2.0;
        }
        let mut q = [0.0_f64; N * N];
        for i in 0..N {
            for j in 0..N {
                let mut sum = 0.0_f64;
                for k in 0..RANK {
                    sum += a[i * RANK + k] * a[j * RANK + k];
                }
                q[i * N + j] = sum;
            }
        }
        let max_diag = (0..N).map(|i| q[i * N + i].abs()).fold(0.0_f64, f64::max);
        let tolerance = (N as f64) * f64::EPSILON * max_diag;
        let unpivoted = unpivoted_min_pivot(&q, N);

        let v = MatrixView::from_row_major(&q, N, N).unwrap();
        let mut ws = [0.0_f64; N * N];
        let pivoted_accepts = require_positive_semidefinite(&v, &mut ws) == Ok(());

        if unpivoted < -tolerance && pivoted_accepts {
            found = Some((attempt, unpivoted, tolerance));
            break;
        }
    }

    let (attempt, unpivoted, tolerance) =
        found.expect("no instance in 500 attempts showed unpivoted refusing while pivoted accepts");
    assert!(
        unpivoted < -tolerance,
        "attempt {attempt}: unpivoted={unpivoted} tolerance={tolerance}"
    );
}

#[test]
fn require_positive_semidefinite_proof_8_accepts_a_negative_trailing_pivot_inside_the_band() {
    // RFC 061 Amendment 3 A3.1: the discriminator fixture's trailing pivot
    // is exactly 0, and the tolerance fixture's is +2.22e-16 — positive —
    // so neither discriminates the sign A2.2's minus exists for. This
    // matrix (conformance/smoke/qp-linear-2d-psd-singular-negative-pivot-
    // 001.toml's `Q`) has a NEGATIVE trailing pivot inside the band:
    // exactly singular PSD in exact rational arithmetic (Q = (1/3) u uᵗ,
    // u = (3,19)), with `361/3` written as the nearest f64,
    // `120.33333333333333`.
    let q = [3.0_f64, 19.0, 19.0, 361.0 / 3.0];
    assert_eq!(q[3].to_bits(), 120.33333333333333_f64.to_bits());
    let v = MatrixView::from_row_major(&q, 2, 2).unwrap();
    let mut ws = [0.0_f64; 4];
    assert_eq!(require_positive_semidefinite(&v, &mut ws), Ok(()));

    // Measured against the actual pivoted algorithm (|120.33..| > |3|
    // pivots index 1 first): d1 = 120.33333333333333,
    // d2 = 3 - (19/d1)*19 = -4.440892098500626e-16, strictly inside
    // -(2 * f64::EPSILON * 120.33333333333333). A strict `d > 0` pivot
    // test would reject this matrix; the shipped predicate accepts it —
    // the opposite trailing-pivot sign from proof 1's discriminator.
    let d1 = q[3];
    let l = q[1] / d1;
    let d2 = q[0] - l * q[1];
    assert_eq!(d2, -4.440892098500626e-16_f64);
    assert!(
        d2 < 0.0,
        "a strict positivity test would wrongly reject this singular PSD matrix, but so \
         would a predicate that only ever saw a non-negative trailing pivot be untested \
         against the sign it exists to admit"
    );
    let tolerance = 2.0_f64 * f64::EPSILON * d1;
    assert!(d2 >= -tolerance, "d2={d2} tolerance={tolerance}");
}
