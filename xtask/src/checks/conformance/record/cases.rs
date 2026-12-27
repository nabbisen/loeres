//! Generated problems, from a fixed seed. Integers only, so that every host
//! generates the same ones.
//!
//! No problem breaks two rules: which of two is reported may differ between
//! releases, and the record must not.

use super::scalar::ONE;

/// Box problems, and constrained problems with rows.
const COUNT: usize = 200;
/// Constrained problems with no rows, which only a server solves.
const NO_ROWS: usize = 20;

/// The sizes of the box problems.
pub(super) const BOX_SIZES: [usize; 5] = [1, 2, 3, 5, 8];
/// The `(variables, rows)` of the constrained problems.
pub(super) const SHAPES: [(usize, usize); 9] = [
    (1, 1),
    (2, 1),
    (2, 2),
    (3, 2),
    (3, 4),
    (5, 4),
    (5, 6),
    (8, 2),
    (8, 6),
];

/// One problem, every value in units of `2^-14`.
pub(super) struct Problem {
    pub(super) n: usize,
    pub(super) q: Vec<i32>,
    pub(super) c: Vec<i32>,
    pub(super) lower: Vec<i32>,
    pub(super) upper: Vec<i32>,
    /// The rows of `A`, each of length `n`.
    pub(super) rows: Vec<Vec<i32>>,
    pub(super) b: Vec<i32>,
    pub(super) start: Vec<i32>,
    pub(super) step: i32,
    pub(super) max_iterations: u32,
    pub(super) tolerance: i32,
    pub(super) projection_max_sweeps: u32,
    pub(super) projection_tolerance: i32,
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// In `low ..= high`.
    fn within(&mut self, low: i32, high: i32) -> i32 {
        let span = u64::from(high.abs_diff(low)) + 1;
        low + (self.next() % span) as i32
    }

    /// `count` eighths in `low ..= high`, as units.
    fn eighths(&mut self, count: usize, low: i32, high: i32) -> Vec<i32> {
        (0..count)
            .map(|_| self.within(low, high) * (ONE / 8))
            .collect()
    }
}

/// `L·Lᵀ + diag(d)`: symmetric and positive semidefinite.
fn quadratic(random: &mut Random, n: usize) -> Vec<i32> {
    let mut lower = vec![0_i32; n * n];
    for i in 0..n {
        for j in 0..=i {
            lower[i * n + j] = random.within(-4, 4);
        }
    }
    let mut q = vec![0_i32; n * n];
    for i in 0..n {
        for j in 0..n {
            let product: i32 = (0..n).map(|k| lower[i * n + k] * lower[j * n + k]).sum();
            q[i * n + j] = product * (ONE / 64);
        }
        q[i * n + i] += [1, 2, 4, 8, 16][random.within(0, 4) as usize] * (ONE / 8);
    }
    q
}

/// The largest power of two `2^-s` with `2^-s · U < 2`, `U` the largest sum of
/// a row's magnitudes: a step at which the gradient step converges.
fn safe_step(q: &[i32], n: usize) -> i32 {
    let bound = q
        .chunks_exact(n)
        .map(|row| row.iter().map(|value| i64::from(value.abs())).sum::<i64>())
        .max()
        .unwrap_or(0);
    let mut step = ONE;
    while i64::from(step) * bound >= 2 * i64::from(ONE) * i64::from(ONE) {
        step /= 2;
    }
    step
}

fn objective_and_box(random: &mut Random, n: usize) -> Problem {
    let q = quadratic(random, n);
    let c = random.eighths(n, -48, 48);
    let lower = random.eighths(n, -32, 0);
    let upper: Vec<i32> = lower
        .iter()
        .map(|low| low + random.within(0, 48) * (ONE / 8))
        .collect();
    let start = random.eighths(n, -48, 48);
    let step = safe_step(&q, n);
    Problem {
        n,
        q,
        c,
        lower,
        upper,
        rows: Vec::new(),
        b: Vec::new(),
        start,
        step,
        max_iterations: 0,
        tolerance: 0,
        projection_max_sweeps: 1,
        projection_tolerance: ONE / 256,
    }
}

pub(super) fn box_problems() -> Vec<Problem> {
    let mut random = Random(0x0082_0B0C);
    (0..COUNT)
        .map(|index| {
            let mut problem = objective_and_box(&mut random, BOX_SIZES[index % BOX_SIZES.len()]);
            // Below the safe step, at it, and above it, where the box holds the
            // point.
            problem.step = match index % 4 {
                0 | 1 => problem.step,
                2 => problem.step / 8,
                _ => problem.step * 3 / 2,
            };
            problem.max_iterations = [1, 3, 12, 100, 1500][(index / 5) % 5];
            problem.tolerance = [ONE / 64, ONE / 1024, ONE / 8192][index % 3];
            problem
        })
        .collect()
}

pub(super) fn constrained_problems() -> Vec<Problem> {
    let mut random = Random(0x0082_C0DE);
    (0..COUNT + NO_ROWS)
        .map(|index| {
            let (n, m) = if index < COUNT {
                SHAPES[index % SHAPES.len()]
            } else {
                (BOX_SIZES[index % BOX_SIZES.len()], 0)
            };
            constrained(&mut random, index, n, m)
        })
        .collect()
}

fn constrained(random: &mut Random, index: usize, n: usize, m: usize) -> Problem {
    let mut problem = objective_and_box(random, n);
    // Every eleventh problem has a row that no point of the box satisfies well,
    // so that the cap binds and the violation stays.
    let tight = index % 11 == 10;
    for row_index in 0..m {
        let mut row = random.eighths(n, -16, 16);
        if row.iter().all(|value| *value == 0) {
            row[0] = ONE / 8;
        }
        let middle: i64 = row
            .iter()
            .zip(problem.lower.iter().zip(&problem.upper))
            .map(|(a, (low, high))| i64::from(*a) * i64::from((low + high) / 2))
            .sum();
        let slack = if tight && row_index == 0 {
            -random.within(200, 400) * (ONE / 8)
        } else {
            random.within(0, 24) * (ONE / 8)
        };
        problem.b.push((middle / i64::from(ONE)) as i32 + slack);
        problem.rows.push(row);
    }
    // Every seventeenth has a step the kernel refuses.
    if index % 17 == 16 {
        problem.step = 1024 * ONE;
    } else if index % 3 == 2 {
        problem.step /= 4;
    }
    let (iterations, sweeps) = [(1, 1), (3, 8), (12, 64), (60, 100), (400, 16)][(index / 9) % 5];
    problem.max_iterations = iterations;
    problem.projection_max_sweeps = sweeps;
    problem.tolerance = [ONE / 64, ONE / 1024, ONE / 8192][index % 3];
    problem.projection_tolerance = [ONE / 256, ONE / 2048, ONE / 8192][(index / 3) % 3];
    problem
}
