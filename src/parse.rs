//! Reading Thai dates from user input.

use laravel::time::civil::{Date, DateTime};
use laravel::time::fmt::strtime::{self, BrokenDownTime};
use laravel::time::tz::TimeZone;
use laravel::time::{Weekday, ZonedDateTime};
use regex::Regex;

use crate::error::Error;
use crate::format::{Options, Segment, segments};
use crate::names::{
    ENGLISH_DAYS, ENGLISH_MONTHS, LONG_DAYS, LONG_MONTHS, SHORT_DAYS, SHORT_MONTHS,
    from_thai_digits,
};

/// Reads Thai text into Jiff's [`BrokenDownTime`], the reverse of [`format`](crate::format()).
///
/// - `%Y` reads a Buddhist-era year (`2569`), and `%y` a two-digit one as 25xx (`69` is 2569),
///   unless [`Options::buddhist_era`] is off. The result holds the Gregorian year.
/// - `%B`, `%b`, `%h`, `%A` and `%a` read Thai month and day names, long or short. English names
///   work too. A day name must match the date.
/// - Thai digits are accepted anywhere.
/// - Every other directive works as it does in Jiff's [`strtime::parse`].
///
/// The result isn't checked to be a real date until you ask for one with
/// [`to_date`](BrokenDownTime::to_date) or the other conversions, as with Jiff. Use
/// [`parse_date`], [`parse_datetime`] or [`parse_zoned_datetime`] to get a checked value directly.
///
/// ```
/// use thaidate::Options;
///
/// let parsed = thaidate::parse("%-d %b %y", "25 ก.พ. 64", Options::new())?;
/// assert_eq!(parsed.to_date().unwrap().to_string(), "2021-02-25");
/// # Ok::<(), thaidate::Error>(())
/// ```
///
/// # Errors
///
/// Returns an error when the input doesn't match the format, or holds a field out of range, such
/// as hour 25.
pub fn parse(format: &str, input: &str, options: Options) -> Result<BrokenDownTime, Error> {
    let fail = |reason: &str| Error::parse(format, input, reason);
    let segments = segments(format)?;
    let ascii_input = from_thai_digits(input);

    let (jiff_format, jiff_input, weekday) = without_names(&segments, &ascii_input)
        .ok_or_else(|| fail("it doesn't match the format"))?;

    let mut time =
        strtime::parse(&jiff_format, &jiff_input).map_err(|error| fail(&error.to_string()))?;

    if options.buddhist_era {
        to_gregorian(&segments, &mut time).map_err(|error| fail(&error.to_string()))?;
    }
    if weekday.is_some() {
        time.set_weekday(weekday);
    }

    Ok(time)
}

/// Reads a Buddhist-era date, such as `25/02/2564` with `%d/%m/%Y`.
///
/// ```
/// let date = thaidate::parse_date("%d/%m/%Y", "25/02/2564")?;
/// assert_eq!(date.to_string(), "2021-02-25");
/// # Ok::<(), thaidate::Error>(())
/// ```
///
/// # Errors
///
/// Returns an error when the input doesn't match the format, the format has no year, month and
/// day, or the date doesn't exist, such as `29/02/2568`.
pub fn parse_date(format: &str, input: &str) -> Result<Date, Error> {
    parse(format, input, Options::new())?
        .to_date()
        .map_err(|error| Error::parse(format, input, &error.to_string()))
}

/// Reads a Buddhist-era date and time. A format without a time reads midnight.
///
/// ```
/// let datetime = thaidate::parse_datetime("%-d %B %Y %H:%M", "๑๐ ตุลาคม ๒๕๖๙ ๐๙:๐๕")?;
/// assert_eq!(datetime.to_string(), "2026-10-10T09:05:00");
/// # Ok::<(), thaidate::Error>(())
/// ```
///
/// # Errors
///
/// Returns an error as [`parse_date`] does, and when the time doesn't exist.
pub fn parse_datetime(format: &str, input: &str) -> Result<DateTime, Error> {
    parse(format, input, Options::new())?
        .to_datetime()
        .map_err(|error| Error::parse(format, input, &error.to_string()))
}

/// Reads a Buddhist-era date and time in a timezone. An offset or timezone written in the input,
/// with `%z`, `%:z` or `%Q`, wins over `zone`.
///
/// ```
/// use laravel::time::tz::TimeZone;
///
/// let bangkok = TimeZone::get("Asia/Bangkok").unwrap();
/// let zoned = thaidate::parse_zoned_datetime("%d/%m/%Y %H:%M", "10/10/2569 23:30", bangkok)?;
/// assert_eq!(zoned.timestamp().to_string(), "2026-10-10T16:30:00Z");
/// # Ok::<(), thaidate::Error>(())
/// ```
///
/// # Errors
///
/// Returns an error as [`parse_datetime`] does.
pub fn parse_zoned_datetime(
    format: &str,
    input: &str,
    zone: TimeZone,
) -> Result<ZonedDateTime, Error> {
    let fail = |error: laravel::time::Error| Error::parse(format, input, &error.to_string());
    let time = parse(format, input, Options::new())?;

    if time.offset().is_some() || time.iana_time_zone().is_some() {
        return time.to_zoned_datetime().map_err(fail);
    }

    time.to_datetime()
        .and_then(|datetime| datetime.to_zoned_datetime(zone))
        .map_err(fail)
}

/// Whether a directive reads a month name, a day name, or neither.
fn name_kind(directive: char) -> Option<NameKind> {
    match directive {
        'B' | 'b' | 'h' => Some(NameKind::Month),
        'A' | 'a' => Some(NameKind::Day),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum NameKind {
    Month,
    Day,
}

/// Rewrites the format and the input so Jiff never reads a name: a month name becomes its number
/// (and `%m`), and a day name is taken out and returned to be checked against the date.
///
/// The input is matched against a pattern built from the format, so only text where a name
/// directive sits counts as a name. Thai text written into the format, such as `พ.ศ.`, never
/// does. Returns `None` when the input doesn't match the format.
fn without_names(segments: &[Segment], input: &str) -> Option<(String, String, Option<Weekday>)> {
    let has_names = segments
        .iter()
        .any(|segment| matches!(segment, Segment::Directive { directive, .. } if name_kind(*directive).is_some()));

    if !has_names {
        return Some((jiff_format(segments), input.to_owned(), None));
    }

    let mut pattern = String::from("(?is)^");
    for segment in segments {
        pattern.push('(');
        match segment {
            Segment::Literal(text) => {
                for (index, word) in text.split_whitespace().enumerate() {
                    if index > 0 || text.starts_with(char::is_whitespace) {
                        pattern.push_str(r"\s*");
                    }
                    pattern.push_str(&regex::escape(word));
                }
                if text.ends_with(char::is_whitespace) {
                    pattern.push_str(r"\s*");
                }
            }
            Segment::Directive { directive, .. } => match name_kind(*directive) {
                Some(NameKind::Month) => pattern.push_str(&alternation(&month_names())),
                Some(NameKind::Day) => pattern.push_str(&alternation(&day_names())),
                None => pattern.push_str(".*?"),
            },
        }
        pattern.push(')');
    }
    pattern.push('$');

    let regex = Regex::new(&pattern).ok()?;
    let captures = regex.captures(input)?;

    let mut format = String::new();
    let mut rewritten = String::new();
    let mut weekday = None;

    for (index, segment) in segments.iter().enumerate() {
        let text = captures.get(index + 1).map_or("", |m| m.as_str());
        match segment {
            Segment::Literal(_) => {
                format.push_str(&text.replace('%', "%%"));
                rewritten.push_str(text);
            }
            Segment::Directive { spec, directive } => match name_kind(*directive) {
                Some(NameKind::Month) => {
                    format.push_str("%m");
                    rewritten.push_str(&format!("{:02}", month_number(text)?));
                }
                Some(NameKind::Day) => {
                    let day = day_number(text)?;
                    let day = i8::try_from(day).ok()?;
                    weekday = Some(Weekday::from_sunday_zero_offset(day).ok()?);
                }
                None => {
                    format.push_str(&Segment::directive_text(spec, *directive));
                    rewritten.push_str(text);
                }
            },
        }
    }

    Some((format, rewritten, weekday))
}

fn jiff_format(segments: &[Segment]) -> String {
    segments
        .iter()
        .map(|segment| match segment {
            Segment::Literal(text) => text.replace('%', "%%"),
            Segment::Directive { spec, directive } => Segment::directive_text(spec, *directive),
        })
        .collect()
}

/// Every month name, with its number (1–12).
fn month_names() -> Vec<(String, usize)> {
    let mut names = Vec::new();
    for (index, (((long, short), english), abbreviation)) in LONG_MONTHS
        .iter()
        .zip(SHORT_MONTHS)
        .zip(ENGLISH_MONTHS)
        .zip(ENGLISH_MONTHS.map(|name| &name[..3]))
        .enumerate()
    {
        for name in [*long, short, english, abbreviation] {
            names.push((name.to_owned(), index + 1));
        }
    }
    names
}

/// Every day name, with its offset from Sunday (0–6).
fn day_names() -> Vec<(String, usize)> {
    let mut names = Vec::new();
    for (index, (((long, short), english), abbreviation)) in LONG_DAYS
        .iter()
        .zip(SHORT_DAYS)
        .zip(ENGLISH_DAYS)
        .zip(ENGLISH_DAYS.map(|name| &name[..3]))
        .enumerate()
    {
        for name in [*long, short, english, abbreviation] {
            names.push((name.to_owned(), index));
        }
    }
    names
}

/// A regex alternation of names, longest first so `พฤหัสบดี` wins over `พ.`.
fn alternation(names: &[(String, usize)]) -> String {
    let mut names: Vec<&str> = names.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names
        .iter()
        .map(|name| regex::escape(name))
        .collect::<Vec<_>>()
        .join("|")
}

fn lookup(names: &[(String, usize)], text: &str) -> Option<usize> {
    names
        .iter()
        .find(|(name, _)| name.to_lowercase() == text.to_lowercase())
        .map(|(_, number)| *number)
}

fn month_number(text: &str) -> Option<usize> {
    lookup(&month_names(), text)
}

fn day_number(text: &str) -> Option<usize> {
    lookup(&day_names(), text)
}

/// Turns the Buddhist-era years Jiff read into Gregorian ones.
fn to_gregorian(
    segments: &[Segment],
    time: &mut BrokenDownTime,
) -> Result<(), laravel::time::Error> {
    let has = |wanted: char| {
        segments
            .iter()
            .any(|segment| matches!(segment, Segment::Directive { directive, .. } if *directive == wanted))
    };

    if let Some(year) = time.year() {
        if has('Y') || has('C') {
            time.set_year(Some(year - 543))?;
        } else if has('y') {
            // Jiff reads `69` as 1969 and `64` as 2064; only the last two digits count.
            time.set_year(Some(1957 + year.rem_euclid(100)))?;
        }
    }

    if let Some(year) = time.iso_week_year() {
        if has('G') {
            time.set_iso_week_year(Some(year - 543))?;
        } else if has('g') {
            time.set_iso_week_year(Some(1957 + year.rem_euclid(100)))?;
        }
    }

    Ok(())
}
