//! A number `f64` cannot hold as written is refused rather than changed.
//!
//! The TOML parser hands over the value it read, which no longer shows that
//! `1e-400` became `0`, or `9007199254740993` became `9007199254740992`. That
//! takes the source text, read here from `toml_edit`'s spans.

use toml_edit::{ImDocument, TableLike, Value};

use super::ReadError;
use crate::text::{KEY_LIMIT, clipped};

/// The `[config]` keys that are read as `f64`. A count has its own rule, which
/// takes no float and no integer past `u32`.
const CONFIG_NUMBERS: &[&str] = &["tolerance", "step_scale", "projection_tolerance"];

/// The first number in `[problem]` or `[config]` that cannot be held, in the
/// file's own order within each table. Keys are already known to be recognised.
pub(super) fn first_unheld(source: &str) -> Result<(), ReadError> {
    let document = ImDocument::parse(source).map_err(|e| ReadError::Toml(e.to_string()))?;
    let table = |name| {
        document
            .as_table()
            .get(name)
            .and_then(|t| t.as_table_like())
    };
    if let Some(problem) = table("problem") {
        check_table(source, problem, |key| Some(key.to_owned()))?;
    }
    if let Some(config) = table("config") {
        check_table(source, config, |key| {
            CONFIG_NUMBERS
                .contains(&key)
                .then(|| format!("[config].{key}"))
        })?;
    }
    Ok(())
}

/// `place` names a key to check, or gives `None` for one that is not a number.
fn check_table(
    source: &str,
    table: &dyn TableLike,
    place: impl Fn(&str) -> Option<String>,
) -> Result<(), ReadError> {
    for (key, item) in table.iter() {
        let (Some(name), Some(value)) = (place(key), item.as_value()) else {
            continue;
        };
        match value.as_array() {
            Some(array) => {
                for (i, element) in array.iter().enumerate() {
                    check_number(source, element, || format!("{name}[{i}]"))?;
                }
            }
            None => check_number(source, value, || name.clone())?,
        }
    }
    Ok(())
}

fn check_number(source: &str, value: &Value, place: impl Fn() -> String) -> Result<(), ReadError> {
    let literal = || {
        let text = value.span().and_then(|span| source.get(span));
        clipped(text.unwrap_or_default(), KEY_LIMIT)
    };
    match value {
        Value::Float(f) if *f.value() == 0.0 => {
            let written = value.span().and_then(|span| source.get(span));
            let mantissa = written.and_then(|text| text.split(['e', 'E']).next());
            if mantissa.is_some_and(|m| m.contains(|c: char| matches!(c, '1'..='9'))) {
                return Err(ReadError::ReadsAsZero {
                    place: place(),
                    literal: literal(),
                });
            }
        }
        Value::Integer(i) => {
            let written = *i.value();
            let read = written as f64;
            if read as i128 != i128::from(written) {
                return Err(ReadError::InexactInteger {
                    place: place(),
                    literal: literal(),
                    read,
                });
            }
        }
        _ => {}
    }
    Ok(())
}
