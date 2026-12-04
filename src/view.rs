//! The `thaidate` and `thai_fiscal_year` MiniJinja filters.

use laravel::time::civil::{Date, DateTime};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ZonedDateTime};
use laravel::view::minijinja::value::{Kwargs, Value, ValueKind};
use laravel::view::minijinja::{Environment, Error, ErrorKind};

use crate::format::{Options, format};
use crate::thai_date::ThaiDate;

/// The format `thaidate` uses when it is given none: `25 กุมภาพันธ์ 2564`.
pub const DEFAULT_FORMAT: &str = "%-d %B %Y";

/// Adds the filters to a MiniJinja environment, reading dates in `zone` unless a template passes
/// `tz=`.
pub(crate) fn register(environment: &mut Environment<'static>, zone: &TimeZone) {
    let format_zone = zone.clone();
    environment.add_filter(
        "thaidate",
        move |value: &Value, format: Option<&str>, kwargs: Kwargs| {
            thaidate(value, format, &kwargs, &format_zone)
        },
    );

    let fiscal_zone = zone.clone();
    environment.add_filter("thai_fiscal_year", move |value: &Value, kwargs: Kwargs| {
        thai_fiscal_year(value, &kwargs, &fiscal_zone)
    });
}

fn thaidate(
    value: &Value,
    format_text: Option<&str>,
    kwargs: &Kwargs,
    zone: &TimeZone,
) -> Result<Value, Error> {
    let zone = zone_from(kwargs, zone)?;
    let options = Options::new()
        .buddhist_era(kwargs.get::<Option<bool>>("buddhist_era")?.unwrap_or(true))
        .thai_digits(kwargs.get::<Option<bool>>("thai_digits")?.unwrap_or(false));
    kwargs.assert_all_used()?;

    let Some(date) = read(value, "thaidate", &zone)? else {
        return Ok(Value::from(()));
    };

    format(format_text.unwrap_or(DEFAULT_FORMAT), &date, options)
        .map(Value::from)
        .map_err(|error| Error::new(ErrorKind::InvalidOperation, format!("`thaidate` {error}")))
}

fn thai_fiscal_year(value: &Value, kwargs: &Kwargs, zone: &TimeZone) -> Result<Value, Error> {
    let zone = zone_from(kwargs, zone)?;
    let buddhist_era = kwargs.get::<Option<bool>>("buddhist_era")?.unwrap_or(true);
    kwargs.assert_all_used()?;

    let Some(date) = read(value, "thai_fiscal_year", &zone)? else {
        return Ok(Value::from(()));
    };

    Ok(Value::from(if buddhist_era {
        date.thai_fiscal_year()
    } else {
        date.thai_fiscal_year_gregorian()
    }))
}

fn zone_from(kwargs: &Kwargs, default: &TimeZone) -> Result<TimeZone, Error> {
    kwargs.get::<Option<&str>>("tz")?.map_or_else(
        || Ok(default.clone()),
        |name| {
            TimeZone::get(name).map_err(|_| {
                Error::new(
                    ErrorKind::InvalidOperation,
                    format!("`{name}` isn't a timezone, such as `Asia/Bangkok` or `UTC`"),
                )
            })
        },
    )
}

/// Reads what the framework's `date` filter reads: a timestamp, a zoned date-time, a civil
/// date-time or date, or a Unix timestamp. Null and undefined read as nothing.
fn read(value: &Value, filter: &str, zone: &TimeZone) -> Result<Option<ZonedDateTime>, Error> {
    if value.is_none() || value.is_undefined() {
        return Ok(None);
    }

    if value.kind() == ValueKind::Number {
        return i64::try_from(value.clone())
            .ok()
            .and_then(|seconds| Timestamp::from_second(seconds).ok())
            .map(|timestamp| Some(timestamp.to_zoned_datetime(zone.clone())))
            .ok_or_else(|| unreadable(filter, &value.to_string()));
    }

    let Some(text) = value.as_str() else {
        return Err(unreadable(filter, &value.to_string()));
    };
    if let Ok(timestamp) = text.parse::<Timestamp>() {
        return Ok(Some(timestamp.to_zoned_datetime(zone.clone())));
    }
    if let Ok(zoned) = text.parse::<ZonedDateTime>() {
        return Ok(Some(zoned.with_time_zone(zone.clone())));
    }
    if let Ok(datetime) = text.parse::<DateTime>() {
        return datetime
            .to_zoned_datetime(zone.clone())
            .map(Some)
            .map_err(|_| unreadable(filter, text));
    }
    if let Ok(date) = text.parse::<Date>() {
        return date
            .to_zoned_datetime(zone.clone())
            .map(Some)
            .map_err(|_| unreadable(filter, text));
    }

    Err(unreadable(filter, text))
}

fn unreadable(filter: &str, value: &str) -> Error {
    Error::new(
        ErrorKind::InvalidOperation,
        format!(
            "`{filter}` can't read `{value}` as a date: give it a timestamp such as `2026-10-05T14:30:00Z`, \
             a date such as `2026-10-05`, or a Unix timestamp"
        ),
    )
}
