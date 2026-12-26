//! Text the tool did not write -- a key, the parser's excerpt, a path, an
//! argument -- made safe to print. Printed raw, it can write a line that reads
//! as the tool's own, or move the cursor over one that is.

/// The most characters of a key name, or of a literal, that are printed.
pub const KEY_LIMIT: usize = 64;
/// The most characters of one line of a quoted message, or of an argument.
pub const LINE_LIMIT: usize = 200;
/// The most lines of a quoted message.
pub const LINES_LIMIT: usize = 12;
/// The most bytes of a quoted message. The two limits above count characters,
/// and twelve lines of four-byte ones would run to several screens.
const BYTES_LIMIT: usize = 3_072;

/// Marks what was cut.
const CUT: char = '…';

/// What a terminal acts on rather than shows: controls, the bidirectional
/// controls, and the two Unicode line separators.
fn is_hazard(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{2066}'..='\u{2069}'
        )
}

/// `text` with every hazard, the newline included, written as its escape, cut
/// at `limit` printed characters. An escape is never cut in two.
pub fn clipped(text: &str, limit: usize) -> String {
    let mut out = String::new();
    let mut printed = 0_usize;
    for c in text.chars() {
        let (piece, width) = if is_hazard(c) {
            let escape = c.escape_default().to_string();
            let width = escape.len();
            (escape, width)
        } else {
            (c.to_string(), 1)
        };
        if width > limit - printed {
            out.push(CUT);
            break;
        }
        out.push_str(&piece);
        printed += width;
    }
    out
}

/// `text` escaped and not cut: for a path, which is useless in part.
pub fn escaped(text: &str) -> String {
    clipped(text, usize::MAX)
}

/// A message of several lines that may quote the file, within the limits above,
/// each line after the first indented by two spaces so that none of them can be
/// taken for a line of the tool's own.
pub fn quoted(message: &str) -> String {
    let lines: Vec<&str> = message.lines().collect();
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let line = clipped(line, LINE_LIMIT);
        let last_allowed = i + 1 == LINES_LIMIT && lines.len() > LINES_LIMIT;
        let too_long = i > 0 && out.len() + line.len() > BYTES_LIMIT;
        if i > 0 {
            out.push_str("\n  ");
        }
        if last_allowed || too_long {
            out.push(CUT);
            break;
        }
        out.push_str(&line);
    }
    out
}

#[cfg(test)]
mod tests;
