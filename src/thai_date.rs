//! Thai formatting and the Thai fiscal year as methods on Jiff's date types.

use laravel::time::civil::{Date, DateTime, Time, date};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ZonedDateTime};

use crate::format::{Options, format};

/// Thai dates as methods on [`ZonedDateTime`], [`Timestamp`], [`civil::Date`](Date) and
/// [`civil::DateTime`](DateTime), next to the framework's [`Dates`](laravel::time::Dates).
///
/// ```
/// use laravel::time::civil::date;
/// use thaidate::ThaiDate;
///
/// let day = date(2026, 10, 10);
///
/// assert_eq!(day.thai_format("%A %-d %B %Y"), "เสาร์ 10 ตุลาคม 2569");
/// assert_eq!(day.thai_fiscal_year(), 2570);
/// assert_eq!(day.start_of_thai_fiscal_year(), date(2026, 10, 1));
/// ```
///
/// A [`Timestamp`] has no timezone, so it formats and finds its fiscal year in UTC. Convert it
/// with `timestamp.in_tz("Asia/Bangkok")` first to use Thai time.
pub trait ThaiDate: Sized {
    /// Formats the value as Thai text with strftime directives, in the Buddhist era. See
    /// [`format`](crate::format()) for the directives.
    ///
    /// # Panics
    ///
    /// Panics when the format is invalid, or when it asks for something the value doesn't have,
    /// such as a time of day from a date, as [`Dates::format`](laravel::time::Dates::format) does.
    /// Use [`format`](crate::format()) to get an error instead.
    #[must_use]
    #[track_caller]
    fn thai_format(&self, format: &str) -> String {
        self.thai_format_with(format, Options::new())
    }

    /// Formats the value as Thai text, with options such as Thai digits or the Gregorian year.
    ///
    /// ```
    /// use laravel::time::civil::date;
    /// use thaidate::{Options, ThaiDate};
    ///
    /// let day = date(2026, 10, 10);
    ///
    /// assert_eq!(day.thai_format_with("%-d %B %Y", Options::new().thai_digits(true)), "๑๐ ตุลาคม ๒๕๖๙");
    /// assert_eq!(day.thai_format_with("%-d %B %Y", Options::new().buddhist_era(false)), "10 ตุลาคม 2026");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics as [`thai_format`](Self::thai_format) does.
    #[must_use]
    #[track_caller]
    fn thai_format_with(&self, format: &str, options: Options) -> String;

    /// The Thai government fiscal year (ปีงบประมาณ) the value falls in, in the Buddhist era. It
    /// runs from 1 October to 30 September and is named after the year it ends in, so
    /// 10 October 2569 falls in fiscal year 2570.
    #[must_use]
    fn thai_fiscal_year(&self) -> i16 {
        self.thai_fiscal_year_gregorian() + 543
    }

    /// The Thai fiscal year the value falls in, as a Gregorian year: 2027 for 10 October 2026.
    #[must_use]
    fn thai_fiscal_year_gregorian(&self) -> i16;

    /// The start of the value's fiscal year: 1 October, at midnight for values with a time.
    #[must_use]
    fn start_of_thai_fiscal_year(&self) -> Self;

    /// The end of the value's fiscal year: 30 September, at the last nanosecond of the day for
    /// values with a time.
    #[must_use]
    fn end_of_thai_fiscal_year(&self) -> Self;
}

fn fiscal_year_of(day: Date) -> i16 {
    if day.month() >= 10 {
        day.year() + 1
    } else {
        day.year()
    }
}

fn fiscal_start(day: Date) -> Date {
    date(fiscal_year_of(day) - 1, 10, 1)
}

fn fiscal_end(day: Date) -> Date {
    date(fiscal_year_of(day), 9, 30)
}

#[track_caller]
fn formatted(result: Result<String, crate::Error>) -> String {
    result.unwrap_or_else(|error| panic!("{error}"))
}

impl ThaiDate for Date {
    #[track_caller]
    fn thai_format_with(&self, format_text: &str, options: Options) -> String {
        formatted(format(format_text, *self, options))
    }

    fn thai_fiscal_year_gregorian(&self) -> i16 {
        fiscal_year_of(*self)
    }

    fn start_of_thai_fiscal_year(&self) -> Self {
        fiscal_start(*self)
    }

    fn end_of_thai_fiscal_year(&self) -> Self {
        fiscal_end(*self)
    }
}

impl ThaiDate for DateTime {
    #[track_caller]
    fn thai_format_with(&self, format_text: &str, options: Options) -> String {
        formatted(format(format_text, *self, options))
    }

    fn thai_fiscal_year_gregorian(&self) -> i16 {
        fiscal_year_of(self.date())
    }

    fn start_of_thai_fiscal_year(&self) -> Self {
        fiscal_start(self.date()).to_datetime(Time::midnight())
    }

    fn end_of_thai_fiscal_year(&self) -> Self {
        fiscal_end(self.date()).to_datetime(Time::MAX)
    }
}

impl ThaiDate for ZonedDateTime {
    #[track_caller]
    fn thai_format_with(&self, format_text: &str, options: Options) -> String {
        formatted(format(format_text, self, options))
    }

    fn thai_fiscal_year_gregorian(&self) -> i16 {
        fiscal_year_of(self.date())
    }

    fn start_of_thai_fiscal_year(&self) -> Self {
        fiscal_start(self.date())
            .to_zoned_datetime(self.time_zone().clone())
            .expect("1 October is within Jiff's supported range")
    }

    fn end_of_thai_fiscal_year(&self) -> Self {
        fiscal_end(self.date())
            .to_zoned_datetime(self.time_zone().clone())
            .and_then(|start| start.end_of_day())
            .expect("30 September is within Jiff's supported range")
    }
}

impl ThaiDate for Timestamp {
    #[track_caller]
    fn thai_format_with(&self, format_text: &str, options: Options) -> String {
        formatted(format(format_text, *self, options))
    }

    fn thai_fiscal_year_gregorian(&self) -> i16 {
        self.to_zoned_datetime(TimeZone::UTC)
            .thai_fiscal_year_gregorian()
    }

    fn start_of_thai_fiscal_year(&self) -> Self {
        self.to_zoned_datetime(TimeZone::UTC)
            .start_of_thai_fiscal_year()
            .timestamp()
    }

    fn end_of_thai_fiscal_year(&self) -> Self {
        self.to_zoned_datetime(TimeZone::UTC)
            .end_of_thai_fiscal_year()
            .timestamp()
    }
}
