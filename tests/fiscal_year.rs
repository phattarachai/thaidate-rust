//! Ported from phattarachai/thaidate's FiscalYearTest.php.

use laravel::time::civil::{date, datetime};
use laravel::time::{Timestamp, ZonedDateTime};
use thaidate::ThaiDate;

#[test]
fn names_the_fiscal_year_after_the_year_it_ends_in() {
    // The last day of FY 2569.
    assert_eq!(
        datetime(2026, 9, 30, 23, 59, 59, 0).thai_fiscal_year(),
        2569
    );
    // The first day of FY 2570.
    assert_eq!(datetime(2026, 10, 1, 0, 0, 0, 0).thai_fiscal_year(), 2570);
    // January is in the fiscal year that started the October before.
    assert_eq!(date(2027, 1, 15).thai_fiscal_year(), 2570);
}

#[test]
fn returns_the_gregorian_fiscal_year() {
    assert_eq!(date(2026, 10, 10).thai_fiscal_year_gregorian(), 2027);
}

#[test]
fn finds_the_start_and_end_of_the_fiscal_year() {
    let moment = datetime(2027, 3, 15, 10, 0, 0, 0);

    assert_eq!(
        moment.start_of_thai_fiscal_year().to_string(),
        "2026-10-01T00:00:00"
    );
    assert_eq!(
        moment.end_of_thai_fiscal_year().to_string(),
        "2027-09-30T23:59:59.999999999"
    );
    assert_eq!(
        date(2026, 10, 10).start_of_thai_fiscal_year(),
        date(2026, 10, 1)
    );
    assert_eq!(
        date(2026, 9, 30).end_of_thai_fiscal_year(),
        date(2026, 9, 30)
    );
}

#[test]
fn keeps_a_zoned_datetimes_timezone() {
    let zoned: ZonedDateTime = "2027-03-15T10:00[Asia/Bangkok]".parse().unwrap();

    assert_eq!(
        zoned.start_of_thai_fiscal_year().to_string(),
        "2026-10-01T00:00:00+07:00[Asia/Bangkok]"
    );
    assert_eq!(
        zoned.end_of_thai_fiscal_year().to_string(),
        "2027-09-30T23:59:59.999999999+07:00[Asia/Bangkok]"
    );
}

#[test]
fn reads_a_timestamp_in_utc() {
    // 30 September 18:00 UTC is already 1 October in Bangkok, but a timestamp counts in UTC.
    let timestamp: Timestamp = "2026-09-30T18:00:00Z".parse().unwrap();

    assert_eq!(timestamp.thai_fiscal_year(), 2569);
    assert_eq!(
        timestamp.in_tz("Asia/Bangkok").unwrap().thai_fiscal_year(),
        2570
    );
    assert_eq!(
        timestamp.start_of_thai_fiscal_year().to_string(),
        "2025-10-01T00:00:00Z"
    );
}
