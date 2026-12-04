//! Formatting dates as Thai text with strftime directives.

use laravel::time::fmt::strtime::BrokenDownTime;

use crate::error::Error;
use crate::names::{LONG_DAYS, LONG_MONTHS, SHORT_DAYS, SHORT_MONTHS, day_index, to_thai_digits};

/// How a date is written: in the Buddhist or the Gregorian era, with Thai or ASCII digits.
///
/// The default writes Buddhist-era years (พ.ศ.) with ASCII digits.
///
/// ```
/// use thaidate::Options;
///
/// let official = Options::new().thai_digits(true);
/// let gregorian = Options::new().buddhist_era(false);
/// # let _ = (official, gregorian);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub(crate) buddhist_era: bool,
    pub(crate) thai_digits: bool,
}

impl Options {
    /// Buddhist-era years and ASCII digits.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buddhist_era: true,
            thai_digits: false,
        }
    }

    /// `true` (the default) writes `%Y`, `%y`, `%C`, `%G` and `%g` in the Buddhist era (พ.ศ.),
    /// 543 years ahead of the Gregorian one. `false` keeps the Gregorian year (ค.ศ.).
    ///
    /// When parsing, it says which era the input's year is in.
    #[must_use]
    pub const fn buddhist_era(mut self, yes: bool) -> Self {
        self.buddhist_era = yes;
        self
    }

    /// `true` writes the date's numbers in Thai digits (๐–๙). Literal text in the format stays as
    /// written. Parsing accepts Thai digits either way.
    #[must_use]
    pub const fn thai_digits(mut self, yes: bool) -> Self {
        self.thai_digits = yes;
        self
    }
}

impl Default for Options {
    fn default() -> Self {
        Self::new()
    }
}

/// One piece of a format: text written as it is, or a `%` directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Segment {
    Literal(String),
    Directive {
        /// The flags, width and colons between `%` and the directive, such as `-` in `%-d`.
        spec: String,
        directive: char,
    },
}

impl Segment {
    /// The directive as Jiff reads it, such as `%-d`.
    pub(crate) fn directive_text(spec: &str, directive: char) -> String {
        format!("%{spec}{directive}")
    }
}

/// Splits a format into literal text and directives. `%%` becomes a literal `%`, and the
/// composite directives `%F`, `%D`, `%x`, `%X` and `%c` become the directives they stand for, so
/// their years follow the era too.
pub(crate) fn segments(format: &str) -> Result<Vec<Segment>, Error> {
    let mut found = Vec::new();
    let mut literal = String::new();
    let mut chars = format.chars();

    while let Some(c) = chars.next() {
        if c != '%' {
            literal.push(c);
            continue;
        }

        let mut spec = String::new();
        let directive = loop {
            match chars.next() {
                Some(c) if c.is_ascii_digit() || "_-0^#.:".contains(c) => spec.push(c),
                Some(c) => break c,
                None => {
                    return Err(Error::format(
                        format,
                        "it ends with an unfinished `%` directive",
                    ));
                }
            }
        };

        if directive == '%' {
            literal.push('%');
            continue;
        }

        if let Some(expansion) = composite(directive) {
            for segment in segments(expansion)? {
                match segment {
                    Segment::Literal(text) => literal.push_str(&text),
                    directive @ Segment::Directive { .. } => {
                        flush(&mut literal, &mut found);
                        found.push(directive);
                    }
                }
            }
            continue;
        }

        flush(&mut literal, &mut found);
        found.push(Segment::Directive { spec, directive });
    }

    flush(&mut literal, &mut found);
    Ok(found)
}

fn flush(literal: &mut String, segments: &mut Vec<Segment>) {
    if !literal.is_empty() {
        segments.push(Segment::Literal(std::mem::take(literal)));
    }
}

/// The directives a composite directive stands for, written the Thai way.
const fn composite(directive: char) -> Option<&'static str> {
    match directive {
        'F' => Some("%Y-%m-%d"),
        'D' => Some("%m/%d/%y"),
        'x' => Some("%d/%m/%Y"),
        'X' | 'T' => Some("%H:%M:%S"),
        'R' => Some("%H:%M"),
        'c' => Some("%a %-d %b %Y %H:%M:%S"),
        _ => None,
    }
}

/// Formats a date as Thai text.
///
/// The format takes the strftime directives of [`Dates::format`](laravel::time::Dates::format).
/// `%A`, `%a`, `%B` and `%b` (or `%h`) write Thai day and month names, and `%Y`, `%y`, `%C`,
/// `%G` and `%g` write Buddhist-era years unless [`Options::buddhist_era`] is off. Every other
/// directive works as it does in Jiff, and text outside directives, Thai included, is written as
/// it is.
///
/// A [`Timestamp`](laravel::time::Timestamp) formats in UTC. Convert it to a
/// [`ZonedDateTime`](laravel::time::ZonedDateTime) first to format it in Thai time.
///
/// ```
/// use laravel::time::civil::date;
/// use thaidate::Options;
///
/// let text = thaidate::format("%A %-d %B %Y", date(2021, 2, 25), Options::new())?;
/// assert_eq!(text, "พฤหัสบดี 25 กุมภาพันธ์ 2564");
/// # Ok::<(), thaidate::Error>(())
/// ```
///
/// # Errors
///
/// Returns an error when the format is invalid, or when it asks for something the value doesn't
/// have, such as a time of day from a date.
pub fn format(
    format: &str,
    value: impl Into<BrokenDownTime>,
    options: Options,
) -> Result<String, Error> {
    let time = value.into();
    let mut output = String::new();

    for segment in segments(format)? {
        match segment {
            Segment::Literal(text) => output.push_str(&text),
            Segment::Directive { spec, directive } => {
                let text = directive_value(format, &time, &spec, directive, options)?;
                if options.thai_digits {
                    output.push_str(&to_thai_digits(&text));
                } else {
                    output.push_str(&text);
                }
            }
        }
    }

    Ok(output)
}

fn directive_value(
    format: &str,
    time: &BrokenDownTime,
    spec: &str,
    directive: char,
    options: Options,
) -> Result<String, Error> {
    let missing = |what: &str| {
        Error::format(
            format,
            &format!("`%{directive}` needs a {what}, which the value doesn't have"),
        )
    };

    let era = |year: i16| {
        if options.buddhist_era {
            i32::from(year) + 543
        } else {
            i32::from(year)
        }
    };

    match directive {
        'A' => Ok(LONG_DAYS[day_index(weekday(time).ok_or_else(|| missing("date"))?)].to_owned()),
        'a' => Ok(SHORT_DAYS[day_index(weekday(time).ok_or_else(|| missing("date"))?)].to_owned()),
        'B' => Ok(LONG_MONTHS[month_index(time).ok_or_else(|| missing("month"))?].to_owned()),
        'b' | 'h' => {
            Ok(SHORT_MONTHS[month_index(time).ok_or_else(|| missing("month"))?].to_owned())
        }
        'Y' if options.buddhist_era => {
            let year = era(time.year().ok_or_else(|| missing("year"))?);
            Ok(pad(year, spec, '0', 4))
        }
        'y' if options.buddhist_era => {
            let year = era(time.year().ok_or_else(|| missing("year"))?);
            Ok(pad(year.rem_euclid(100), spec, '0', 2))
        }
        'C' if options.buddhist_era => {
            let year = era(time.year().ok_or_else(|| missing("year"))?);
            Ok(pad(year.div_euclid(100), spec, '0', 2))
        }
        'G' if options.buddhist_era => {
            let year = era(iso_week_year(time).ok_or_else(|| missing("date"))?);
            Ok(pad(year, spec, '0', 4))
        }
        'g' if options.buddhist_era => {
            let year = era(iso_week_year(time).ok_or_else(|| missing("date"))?);
            Ok(pad(year.rem_euclid(100), spec, '0', 2))
        }
        _ => time
            .to_string(Segment::directive_text(spec, directive))
            .map_err(|error| Error::format(format, &error.to_string())),
    }
}

fn weekday(time: &BrokenDownTime) -> Option<laravel::time::Weekday> {
    time.weekday()
        .or_else(|| time.to_date().ok().map(|date| date.weekday()))
}

fn month_index(time: &BrokenDownTime) -> Option<usize> {
    time.month()
        .and_then(|month| usize::try_from(month - 1).ok())
}

fn iso_week_year(time: &BrokenDownTime) -> Option<i16> {
    time.iso_week_year()
        .or_else(|| time.to_date().ok().map(|date| date.iso_week_date().year()))
}

/// Writes a number padded the way strftime pads it: `-` for no padding, `_` for spaces, `0` for
/// zeros, and an optional width.
fn pad(number: i32, spec: &str, default_fill: char, default_width: usize) -> String {
    let mut fill = Some(default_fill);
    let mut width = String::new();
    for c in spec.chars() {
        match c {
            '-' => fill = None,
            '_' => fill = Some(' '),
            '0' if width.is_empty() => fill = Some('0'),
            c if c.is_ascii_digit() => width.push(c),
            _ => {}
        }
    }
    let width = width.parse().unwrap_or(default_width);
    let digits = number.unsigned_abs().to_string();
    let sign = if number < 0 { "-" } else { "" };

    match fill {
        None => format!("{sign}{digits}"),
        Some(fill) => {
            let padding = width.saturating_sub(digits.len() + sign.len());
            if fill == '0' {
                format!("{sign}{}{digits}", "0".repeat(padding))
            } else {
                format!("{}{sign}{digits}", fill.to_string().repeat(padding))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_a_format_into_literals_and_directives() {
        assert_eq!(
            segments("วัน%Aที่ %-d 100%%").unwrap(),
            vec![
                Segment::Literal("วัน".into()),
                Segment::Directive {
                    spec: String::new(),
                    directive: 'A'
                },
                Segment::Literal("ที่ ".into()),
                Segment::Directive {
                    spec: "-".into(),
                    directive: 'd'
                },
                Segment::Literal(" 100%".into()),
            ]
        );
    }

    #[test]
    fn rejects_an_unfinished_directive() {
        assert!(segments("%-").is_err());
    }

    #[test]
    fn pads_like_strftime() {
        assert_eq!(pad(7, "", '0', 2), "07");
        assert_eq!(pad(7, "-", '0', 2), "7");
        assert_eq!(pad(7, "_", '0', 2), " 7");
        assert_eq!(pad(2569, "6", '0', 4), "002569");
    }
}
