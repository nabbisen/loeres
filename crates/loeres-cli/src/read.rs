//! The file a stranger writes (RFC 064 §3.1): two TOML tables, `[problem]`
//! and an optional `[config]`, and nothing else at the top level.
//!
//! Every refusal this module produces is named by [`ReadError`], which knows
//! both the human-authored detail (naming the key, or the two lengths that
//! disagree) and the [`SolverError`] it is honestly classified as — the only
//! thing [`loeres::refusal_class`] needs to decide the exit status.

use loeres::{Extent, Fault, Input, InputFault, SolverError};
use toml::Value;
use toml::map::Map;

use crate::text::{KEY_LIMIT, clipped, quoted};

mod literals;

/// The nine `[problem]` keys RFC 064 §3.1 names and no others (measured
/// against the corpus in RFC 064 §9 M3: zero fall outside this set).
pub const PROBLEM_KEYS: &[&str] = &[
    "lower",
    "upper",
    "quadratic",
    "linear",
    "quadratic_diag",
    "center",
    "constraint_matrix",
    "constraint_rhs",
    "initial",
];

/// The five `[config]` keys RFC 064 §3.1 names, every one optional.
pub const CONFIG_KEYS: &[&str] = &[
    "max_iterations",
    "tolerance",
    "step_scale",
    "projection_max_sweeps",
    "projection_tolerance",
];

/// RFC 064 §3.1: a file carrying any of these is a conformance fixture, not
/// a problem file. RFC 047 §3.1 predicted exactly this collision.
const FIXTURE_MARKERS: &[&str] = &[
    "expected",
    "fixture_id",
    "fixture_contract",
    "conformance_groups",
];

/// RFC 079 §3.4: the most variables this door takes. Its limit, not the
/// library's.
pub const MAX_VARIABLES: usize = 4096;
/// The largest problem file this door reads: 8 MiB.
pub const MAX_PROBLEM_FILE_BYTES: u64 = 8 * 1024 * 1024;

/// RFC 064 A1.3: the door's own defaults, sourced from the corpus rather than
/// invented. `step_scale` has no entry here — its default is computed from
/// the problem (`suggested_step_scale`), not stated as a number.
pub const DEFAULT_MAX_ITERATIONS: u32 = 5_000;
pub const DEFAULT_TOLERANCE: f64 = 1e-10;
pub const DEFAULT_PROJECTION_MAX_SWEEPS: u32 = 100_000;
pub const DEFAULT_PROJECTION_TOLERANCE: f64 = 1e-10;

/// A door-format problem, `n` and `m` derived rather than declared (RFC 064
/// §3.1 item 1).
#[derive(Clone, Debug)]
pub struct Problem {
    pub n: usize,
    pub m: usize,
    /// `Q`, flat row-major, `n²` entries, already translated from the sugar
    /// form if that is what the file wrote.
    pub quadratic: Vec<f64>,
    /// `c`, `n` entries, likewise already translated.
    pub linear: Vec<f64>,
    pub lower: Vec<f64>,
    pub upper: Vec<f64>,
    /// Row-major `m × n`; empty when `m == 0`.
    pub constraint_matrix: Vec<f64>,
    pub constraint_rhs: Vec<f64>,
    pub initial: Vec<f64>,
    /// Whether `initial` is the door's own clamp-of-zero default rather than
    /// a value the file wrote (RFC 064 §3.1 item 3).
    pub initial_is_default: bool,
    /// RFC 072 S2: `Some` only when the file used the sugar objective form
    /// (`quadratic_diag`/`center`) rather than the general one
    /// (`quadratic`/`linear`). `center`'s own values are not otherwise kept
    /// anywhere once `linear` is derived from them, so a refusal that must
    /// name `center` rather than `linear` -- the file's own vocabulary, not
    /// the kernel's (RFC 072 §0.4, §3) -- needs this kept alongside the
    /// derivation.
    pub sugar_objective: Option<SugarObjectiveTrace>,
}

/// RFC 072 S2: what `build_problem` learned about `center` and
/// `quadratic_diag` while deriving `quadratic`/`linear` from them, kept only
/// for diagnosis -- nothing here is read by the solve itself.
#[derive(Clone, Copy, Debug)]
pub struct SugarObjectiveTrace {
    /// The first `i` with `center[i]` not finite, as the file wrote it.
    /// `quadratic_diag[i]` not finite needs no twin field: it lands in
    /// `quadratic[i * n + i]` unchanged, so the generic scan over
    /// `quadratic` already finds it.
    pub center_first_non_finite: Option<usize>,
    /// Whether some `i` had `quadratic_diag[i]` and `center[i]` both finite
    /// yet `-(quadratic_diag[i] * center[i])` overflow -- RFC 072 §1.2's
    /// defect, the reason this project exists.
    pub derivation_overflowed: bool,
}

/// A door-format `[config]`, every key defaulted per RFC 064 A1.3 except
/// `step_scale`, whose default is computed from the problem rather than
/// stated as a constant (RFC 064 §3.2).
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub max_iterations: u32,
    pub tolerance: f64,
    pub step_scale: Option<f64>,
    pub projection_max_sweeps: u32,
    pub projection_tolerance: f64,
}

/// Every way this module refuses a file, each carrying what a human needs to
/// fix it and, via [`ReadError::as_solver_error`], the [`SolverError`] that
/// decides its exit status.
#[derive(Clone, Debug)]
pub enum ReadError {
    Toml(String),
    ConformanceFixture(&'static str),
    UnknownTopLevelKey(String),
    MissingProblemTable,
    NotATable(&'static str),
    UnknownProblemKey(String),
    UnknownConfigKey(String),
    MissingRequiredKey(&'static str),
    InvalidValue(String, &'static str),
    /// A float that is not written as zero and would be read as `0`.
    ReadsAsZero {
        place: String,
        literal: String,
    },
    /// An integer `f64` cannot hold exactly; `read` is what it would become.
    InexactInteger {
        place: String,
        literal: String,
        read: f64,
    },
    BothObjectiveForms,
    NeitherObjectiveForm,
    IncompleteObjectiveForm(&'static str),
    ConstraintKeysPartial,
    /// More than [`MAX_PROBLEM_FILE_BYTES`]; `bytes` where the file has a size.
    FileTooLarge {
        bytes: Option<u64>,
    },
    /// More than [`MAX_VARIABLES`].
    TooManyVariables(usize),
    /// `key` holds `actual` numbers where `needs` says how many.
    Dimension {
        key: &'static str,
        actual: usize,
        needs: Needs,
    },
}

/// The length a key must have, in terms of the two the file fixes: `n`, the
/// length of `lower`, and `m`, the length of `constraint_rhs` (RFC 079 §3.5).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Needs {
    PerVariable { n: usize },
    Square { n: usize },
    PerRowAndVariable { m: usize, n: usize },
}

impl Needs {
    fn count(self) -> usize {
        match self {
            Self::PerVariable { n } => n,
            Self::Square { n } => n.saturating_mul(n),
            Self::PerRowAndVariable { m, n } => m.saturating_mul(n),
        }
    }

    fn explanation(self) -> String {
        match self {
            Self::PerVariable { n } => {
                format!("one per variable, where n = {n} is the length of `lower`")
            }
            Self::Square { n } => format!("n × n, where n = {n} is the length of `lower`"),
            Self::PerRowAndVariable { m, n } => format!(
                "m × n, where m = {m} is the length of `constraint_rhs` and n = {n} is the \
                 length of `lower`"
            ),
        }
    }
}

impl ReadError {
    /// RFC 064 §3.3: the classification this refusal is honestly described
    /// by, which is all [`loeres::refusal_class`] needs to pick an exit
    /// status. Every arm here is a decision, not a guess: a dimension
    /// disagreement is literally [`SolverError::DimensionMismatch`]; the two
    /// mutually-exclusive-objective-form cases are the file-level properties
    /// RFC 058 S1 assigns to [`SolverError::UnsupportedProblemStructure`];
    /// everything else is a malformed or out-of-scope file,
    /// [`SolverError::InvalidInput`] with no closer name than *unspecified,
    /// rejected*: [`detail`](Self::detail) is what says what is wrong.
    #[must_use]
    pub fn as_solver_error(&self) -> SolverError {
        match self {
            Self::Dimension { key, actual, needs } => SolverError::DimensionMismatch {
                input: input_of_key(key),
                extent: Extent::Length,
                expected: u32::try_from(needs.count()).unwrap_or(u32::MAX),
                actual: u32::try_from(*actual).unwrap_or(u32::MAX),
            },
            Self::BothObjectiveForms | Self::NeitherObjectiveForm => {
                SolverError::UnsupportedProblemStructure
            }
            Self::Toml(_)
            | Self::ConformanceFixture(_)
            | Self::UnknownTopLevelKey(_)
            | Self::MissingProblemTable
            | Self::NotATable(_)
            | Self::UnknownProblemKey(_)
            | Self::UnknownConfigKey(_)
            | Self::MissingRequiredKey(_)
            | Self::InvalidValue(_, _)
            | Self::ReadsAsZero { .. }
            | Self::InexactInteger { .. }
            | Self::IncompleteObjectiveForm(_)
            | Self::ConstraintKeysPartial
            | Self::FileTooLarge { .. }
            | Self::TooManyVariables(_) => {
                SolverError::InvalidInput(InputFault::new(Input::Unspecified, Fault::Rejected))
            }
        }
    }

    /// The human-facing detail: RFC 064 §3.1 requires every refusal in this
    /// module to name the key, or the two lengths, responsible.
    #[must_use]
    pub fn detail(&self) -> String {
        match self {
            Self::Toml(message) => {
                format!("the file is not valid TOML: {}", quoted(message))
            }
            Self::ConformanceFixture(key) => format!(
                "this looks like a conformance fixture, not a problem file: it carries `{key}`; \
                 remove `[expected]`, `fixture_id`, `fixture_contract` and `conformance_groups`, \
                 keeping only `[problem]` and `[config]`"
            ),
            Self::UnknownTopLevelKey(key) => format!(
                "unknown top-level key `{}`; only `[problem]` and `[config]` are recognised",
                clipped(key, KEY_LIMIT)
            ),
            Self::MissingProblemTable => "missing the `[problem]` table".to_owned(),
            Self::NotATable(key) => format!("`{key}` must be a table"),
            Self::UnknownProblemKey(key) => format!(
                "unknown key `{}` in `[problem]`; the recognised keys are {PROBLEM_KEYS:?}",
                clipped(key, KEY_LIMIT)
            ),
            Self::UnknownConfigKey(key) => format!(
                "unknown key `{}` in `[config]`; the recognised keys are {CONFIG_KEYS:?}",
                clipped(key, KEY_LIMIT)
            ),
            Self::MissingRequiredKey(key) => format!("missing required key `{key}` in `[problem]`"),
            Self::InvalidValue(key, reason) => {
                format!("`{}`: {reason}", clipped(key, KEY_LIMIT))
            }
            Self::ReadsAsZero { place, literal } => format!(
                "`{place}`: the number `{literal}` is not zero and is too small to be held; it \
                 would be read as `0`"
            ),
            Self::InexactInteger {
                place,
                literal,
                read,
            } => format!(
                "`{place}`: the integer `{literal}` cannot be held exactly; it would be read as \
                 `{read}`"
            ),
            Self::BothObjectiveForms => "`[problem]` carries both the general objective \
                (`quadratic`/`linear`) and the sugar objective (`quadratic_diag`/`center`); \
                write exactly one"
                .to_owned(),
            Self::NeitherObjectiveForm => "`[problem]` carries neither objective form: write \
                `quadratic` and `linear`, or `quadratic_diag` and `center`"
                .to_owned(),
            Self::IncompleteObjectiveForm(detail) => (*detail).to_owned(),
            Self::ConstraintKeysPartial => "`constraint_matrix` and `constraint_rhs` must both \
                be present or both be absent"
                .to_owned(),
            Self::FileTooLarge { bytes } => {
                let size = bytes.map_or_else(
                    || format!("more than {MAX_PROBLEM_FILE_BYTES} bytes"),
                    |bytes| format!("{bytes} bytes"),
                );
                format!(
                    "the problem file is {size}, and this door reads at most \
                     {MAX_PROBLEM_FILE_BYTES} bytes (8 MiB); solve a larger problem with the \
                     `loeres` library"
                )
            }
            Self::TooManyVariables(n) => format!(
                "`[problem]` describes {n} variables (the length of `lower`), and this door \
                 takes at most {MAX_VARIABLES}; solve a larger problem with the `loeres` library"
            ),
            Self::Dimension { key, actual, needs } => {
                let entries = if *actual == 1 { "entry" } else { "entries" };
                format!(
                    "`{key}` has {actual} {entries} and needs {}: {}",
                    needs.count(),
                    needs.explanation()
                )
            }
        }
    }
}

/// Read and validate a door-format file's text, per RFC 064 §3.1.
pub fn read(source: &str) -> Result<(Problem, Config), ReadError> {
    let document: Value = source
        .parse()
        .map_err(|e: toml::de::Error| ReadError::Toml(e.to_string()))?;
    let Value::Table(top) = document else {
        return Err(ReadError::Toml("the top level must be a table".to_owned()));
    };

    for marker in FIXTURE_MARKERS {
        if top.contains_key(*marker) {
            return Err(ReadError::ConformanceFixture(marker));
        }
    }
    for key in top.keys() {
        if key != "problem" && key != "config" {
            return Err(ReadError::UnknownTopLevelKey(key.clone()));
        }
    }

    let problem_table = match top.get("problem") {
        None => return Err(ReadError::MissingProblemTable),
        Some(Value::Table(table)) => table,
        Some(_) => return Err(ReadError::NotATable("problem")),
    };
    for key in problem_table.keys() {
        if !PROBLEM_KEYS.contains(&key.as_str()) {
            return Err(ReadError::UnknownProblemKey(key.clone()));
        }
    }

    let config_table = match top.get("config") {
        None => None,
        Some(Value::Table(table)) => Some(table),
        Some(_) => return Err(ReadError::NotATable("config")),
    };
    if let Some(table) = config_table {
        for key in table.keys() {
            if !CONFIG_KEYS.contains(&key.as_str()) {
                return Err(ReadError::UnknownConfigKey(key.clone()));
            }
        }
    }

    literals::first_unheld(source)?;

    let problem = build_problem(problem_table)?;
    let empty = Map::new();
    let config = build_config(config_table.unwrap_or(&empty))?;
    Ok((problem, config))
}

fn vec_f64(table: &Map<String, Value>, key: &str) -> Result<Option<Vec<f64>>, ReadError> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::Array(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let value = match item {
                    Value::Float(f) => *f,
                    Value::Integer(i) => *i as f64,
                    _ => {
                        return Err(ReadError::InvalidValue(
                            key.to_owned(),
                            "must be an array of numbers",
                        ));
                    }
                };
                out.push(value);
            }
            Ok(Some(out))
        }
        Some(_) => Err(ReadError::InvalidValue(
            key.to_owned(),
            "must be an array of numbers",
        )),
    }
}

fn f64_scalar(table: &Map<String, Value>, key: &str) -> Result<Option<f64>, ReadError> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::Float(f)) => Ok(Some(*f)),
        Some(Value::Integer(i)) => Ok(Some(*i as f64)),
        Some(_) => Err(ReadError::InvalidValue(key.to_owned(), "must be a number")),
    }
}

/// What a count in `[config]` may be (RFC 079 §3.9). `0` parses and is
/// refused with its own sentence where the solve is configured.
const COUNT_RANGE: &str = "must be a whole number from 1 to 4294967295";

fn u32_scalar(table: &Map<String, Value>, key: &str) -> Result<Option<u32>, ReadError> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::Integer(i)) => u32::try_from(*i)
            .map(Some)
            .map_err(|_| ReadError::InvalidValue(key.to_owned(), COUNT_RANGE)),
        Some(_) => Err(ReadError::InvalidValue(key.to_owned(), COUNT_RANGE)),
    }
}

/// The part of the problem a key of the file describes.
pub(crate) fn input_of_key(key: &str) -> Input {
    match key {
        "[config].step_scale" => Input::Step,
        "[config].tolerance" => Input::Tolerance,
        "[config].projection_tolerance" => Input::ProjectionTolerance,
        "lower" => Input::LowerBound,
        "upper" => Input::UpperBound,
        "quadratic" | "quadratic_diag" => Input::Hessian,
        "linear" | "center" => Input::LinearTerm,
        "constraint_matrix" => Input::ConstraintMatrix,
        "constraint_rhs" => Input::ConstraintRhs,
        "initial" => Input::Start,
        _ => Input::Unspecified,
    }
}

fn require_len(key: &'static str, actual: usize, needs: Needs) -> Result<(), ReadError> {
    if actual == needs.count() {
        Ok(())
    } else {
        Err(ReadError::Dimension { key, actual, needs })
    }
}

fn build_problem(table: &Map<String, Value>) -> Result<Problem, ReadError> {
    let lower = vec_f64(table, "lower")?.ok_or(ReadError::MissingRequiredKey("lower"))?;
    let upper = vec_f64(table, "upper")?.ok_or(ReadError::MissingRequiredKey("upper"))?;
    let n = lower.len();
    // Before anything is allocated from `n`: the sugar form builds `n × n`.
    if n > MAX_VARIABLES {
        return Err(ReadError::TooManyVariables(n));
    }
    require_len("upper", upper.len(), Needs::PerVariable { n })?;

    let quadratic_general = vec_f64(table, "quadratic")?;
    let linear_general = vec_f64(table, "linear")?;
    let quadratic_diag = vec_f64(table, "quadratic_diag")?;
    let center = vec_f64(table, "center")?;

    let general_present = quadratic_general.is_some() || linear_general.is_some();
    let sugar_present = quadratic_diag.is_some() || center.is_some();
    if general_present && sugar_present {
        return Err(ReadError::BothObjectiveForms);
    }
    let (quadratic, linear, sugar_objective) = if general_present {
        let quadratic = quadratic_general.ok_or(ReadError::IncompleteObjectiveForm(
            "the general objective form needs both `quadratic` and `linear`; `linear` is \
             present but `quadratic` is not",
        ))?;
        let linear = linear_general.ok_or(ReadError::IncompleteObjectiveForm(
            "the general objective form needs both `quadratic` and `linear`; `quadratic` is \
             present but `linear` is not",
        ))?;
        require_len("quadratic", quadratic.len(), Needs::Square { n })?;
        require_len("linear", linear.len(), Needs::PerVariable { n })?;
        (quadratic, linear, None)
    } else if sugar_present {
        let diag = quadratic_diag.ok_or(ReadError::IncompleteObjectiveForm(
            "the sugar objective form needs both `quadratic_diag` and `center`; `center` is \
             present but `quadratic_diag` is not",
        ))?;
        let center = center.ok_or(ReadError::IncompleteObjectiveForm(
            "the sugar objective form needs both `quadratic_diag` and `center`; \
             `quadratic_diag` is present but `center` is not",
        ))?;
        require_len("quadratic_diag", diag.len(), Needs::PerVariable { n })?;
        require_len("center", center.len(), Needs::PerVariable { n })?;
        // RFC 058 S1: Q = diag(quadratic_diag), c = -(quadratic_diag ⊙ center).
        let mut quadratic = vec![0.0_f64; n * n];
        let mut linear = vec![0.0_f64; n];
        let mut center_first_non_finite = None;
        let mut derivation_overflowed = false;
        for i in 0..n {
            quadratic[i * n + i] = diag[i];
            linear[i] = -(diag[i] * center[i]);
            if !center[i].is_finite() && center_first_non_finite.is_none() {
                center_first_non_finite = Some(i);
            }
            if diag[i].is_finite() && center[i].is_finite() && !linear[i].is_finite() {
                derivation_overflowed = true;
            }
        }
        (
            quadratic,
            linear,
            Some(SugarObjectiveTrace {
                center_first_non_finite,
                derivation_overflowed,
            }),
        )
    } else {
        return Err(ReadError::NeitherObjectiveForm);
    };

    let constraint_matrix_raw = vec_f64(table, "constraint_matrix")?;
    let constraint_rhs_raw = vec_f64(table, "constraint_rhs")?;
    let (constraint_matrix, constraint_rhs) = match (constraint_matrix_raw, constraint_rhs_raw) {
        (None, None) => (Vec::new(), Vec::new()),
        (Some(matrix), Some(rhs)) => {
            let needs = Needs::PerRowAndVariable { m: rhs.len(), n };
            require_len("constraint_matrix", matrix.len(), needs)?;
            (matrix, rhs)
        }
        _ => return Err(ReadError::ConstraintKeysPartial),
    };
    let m = constraint_rhs.len();

    let initial_raw = vec_f64(table, "initial")?;
    let (initial, initial_is_default) = match initial_raw {
        Some(values) => {
            require_len("initial", values.len(), Needs::PerVariable { n })?;
            (values, false)
        }
        None => {
            // RFC 064 §3.1: the componentwise clamp of the zero vector into
            // [lower, upper]. Written without `f64::clamp`, which panics if
            // `lower > upper` -- a box the door does not itself validate.
            let clamped = (0..n)
                .map(|i| {
                    if 0.0 < lower[i] {
                        lower[i]
                    } else if 0.0 > upper[i] {
                        upper[i]
                    } else {
                        0.0
                    }
                })
                .collect();
            (clamped, true)
        }
    };

    Ok(Problem {
        n,
        m,
        quadratic,
        linear,
        lower,
        upper,
        constraint_matrix,
        constraint_rhs,
        initial,
        initial_is_default,
        sugar_objective,
    })
}

fn build_config(table: &Map<String, Value>) -> Result<Config, ReadError> {
    Ok(Config {
        max_iterations: u32_scalar(table, "max_iterations")?.unwrap_or(DEFAULT_MAX_ITERATIONS),
        tolerance: f64_scalar(table, "tolerance")?.unwrap_or(DEFAULT_TOLERANCE),
        step_scale: f64_scalar(table, "step_scale")?,
        projection_max_sweeps: u32_scalar(table, "projection_max_sweeps")?
            .unwrap_or(DEFAULT_PROJECTION_MAX_SWEEPS),
        projection_tolerance: f64_scalar(table, "projection_tolerance")?
            .unwrap_or(DEFAULT_PROJECTION_TOLERANCE),
    })
}

#[cfg(test)]
mod tests;
