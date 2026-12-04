//! Ported from phattarachai/thaidate's ThaidateTest.php and LaravelTest.php. PHP `date()` tokens
//! become strftime directives: `j` is `%-d`, `D` `%a`, `l` `%A`, `M` `%b`, `F` `%B`, `y` `%y`,
//! `Y` `%Y`, `n` `%-m`, `H:i` `%H:%M`.

use laravel::time::civil::{date, datetime};
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ZonedDateTime};
use thaidate::{LONG_MONTHS, Options, ThaiDate};

fn bangkok(text: &str) -> ZonedDateTime {
    format!("{text}[Asia/Bangkok]").parse().unwrap()
}

#[test]
fn converts_a_short_day_month_year_format() {
    assert_eq!(
        date(2021, 2, 25).thai_format("%a %-d %b %y"),
        "พฤ. 25 ก.พ. 64"
    );
}

#[test]
fn converts_a_date_in_the_1900s() {
    assert_eq!(
        date(1987, 11, 28).thai_format("%a %-d %b %y"),
        "ส. 28 พ.ย. 30"
    );
}

#[test]
fn converts_a_date_in_the_2000s() {
    assert_eq!(
        date(2021, 11, 28).thai_format("%a %-d %b %y"),
        "อา. 28 พ.ย. 64"
    );
}

#[test]
fn converts_a_long_format() {
    assert_eq!(
        date(2021, 2, 25).thai_format("%A %-d %B %Y"),
        "พฤหัสบดี 25 กุมภาพันธ์ 2564"
    );
}

#[test]
fn converts_from_a_civil_datetime() {
    assert_eq!(
        datetime(2021, 2, 25, 9, 30, 0, 0).thai_format("%-d %b %Y %H:%M"),
        "25 ก.พ. 2564 09:30"
    );
}

#[test]
fn keeps_the_gregorian_year_when_the_buddhist_era_is_off() {
    assert_eq!(
        date(2021, 2, 25).thai_format_with("%A %-d %B %Y", Options::new().buddhist_era(false)),
        "พฤหัสบดี 25 กุมภาพันธ์ 2021"
    );
}

#[test]
fn pads_a_buddhist_era_two_digit_year_with_a_leading_zero() {
    assert_eq!(date(2057, 6, 1).thai_format("%y"), "00");
    assert_eq!(date(2058, 6, 1).thai_format("%y"), "01");
}

#[test]
fn formats_a_zoned_datetime_in_its_own_timezone() {
    assert_eq!(
        bangkok("2026-10-10T23:30").thai_format("%A %-d %B %Y %H:%M"),
        "เสาร์ 10 ตุลาคม 2569 23:30"
    );
}

#[test]
fn formats_a_utc_value_in_utc_even_when_thai_time_is_a_day_ahead() {
    let utc: ZonedDateTime = "2026-12-31T20:00[UTC]".parse().unwrap();

    assert_eq!(
        utc.thai_format("%a %-d %b %Y %H:%M"),
        "พฤ. 31 ธ.ค. 2569 20:00"
    );
    assert_eq!(
        utc.with_time_zone(TimeZone::get("Asia/Bangkok").unwrap())
            .thai_format("%-d %B %Y %H:%M"),
        "1 มกราคม 2570 03:00"
    );
}

#[test]
fn formats_a_timestamp_in_utc() {
    let timestamp: Timestamp = "2026-10-10T16:30:00Z".parse().unwrap();

    assert_eq!(
        timestamp.thai_format("%-d %B %Y %H:%M"),
        "10 ตุลาคม 2569 16:30"
    );
}

#[test]
fn leaves_escaped_percent_signs_as_literals() {
    assert_eq!(
        date(2026, 10, 10).thai_format("%-d %B %%Y %Y"),
        "10 ตุลาคม %Y 2569"
    );
}

#[test]
fn translates_every_directive_when_a_format_holds_several() {
    let day = date(2026, 10, 10);

    assert_eq!(
        day.thai_format("%A (%a) %-d %B (%b)"),
        "เสาร์ (ส.) 10 ตุลาคม (ต.ค.)"
    );
    assert_eq!(day.thai_format("%Y / %y / %G"), "2569 / 69 / 2569");
}

#[test]
fn passes_thai_text_and_other_directives_through_unchanged() {
    assert_eq!(
        datetime(2026, 10, 10, 9, 5, 0, 0).thai_format("วัน%Aที่ %-d %B พ.ศ.%Y เวลา %H:%M น."),
        "วันเสาร์ที่ 10 ตุลาคม พ.ศ.2569 เวลา 09:05 น."
    );
}

#[test]
fn prints_the_date_in_thai_digits() {
    let thai_digits = Options::new().thai_digits(true);

    assert_eq!(
        datetime(2026, 10, 10, 9, 5, 0, 0).thai_format_with("%-d %B %Y เวลา %H:%M", thai_digits),
        "๑๐ ตุลาคม ๒๕๖๙ เวลา ๐๙:๐๕"
    );
    assert_eq!(
        date(2026, 10, 10).thai_format_with("%-d/%-m/%Y", thai_digits.buddhist_era(false)),
        "๑๐/๑๐/๒๐๒๖"
    );
    assert_eq!(
        date(2021, 2, 25).thai_format_with("%-d %B %Y", thai_digits),
        "๒๕ กุมภาพันธ์ ๒๕๖๔"
    );
}

#[test]
fn leaves_literal_digits_in_the_format_as_written_in_thai_digits_mode() {
    assert_eq!(
        date(2026, 10, 10).thai_format_with("%-d %B %Y 1", Options::new().thai_digits(true)),
        "๑๐ ตุลาคม ๒๕๖๙ 1"
    );
}

#[test]
fn writes_composite_directives_with_the_buddhist_era_year() {
    let moment = datetime(2026, 10, 10, 9, 5, 7, 0);

    assert_eq!(moment.thai_format("%F"), "2569-10-10");
    assert_eq!(moment.thai_format("%x"), "10/10/2569");
    assert_eq!(moment.thai_format("%c"), "ส. 10 ต.ค. 2569 09:05:07");
    assert_eq!(moment.thai_format("%C"), "25");
}

#[test]
fn honours_padding_flags_on_buddhist_era_years() {
    assert_eq!(
        date(2026, 10, 10).thai_format("%6Y|%_6Y|%-y"),
        "002569|  2569|69"
    );
    assert_eq!(date(2044, 10, 10).thai_format("%-y|%y"), "87|87");
    assert_eq!(date(2050, 1, 1).thai_format("%-y|%y"), "93|93");
    assert_eq!(date(2060, 1, 1).thai_format("%-y|%y"), "3|03");
}

#[test]
fn returns_an_error_for_an_invalid_format() {
    let error = thaidate::format("%-d %B %", date(2026, 10, 10), Options::new()).unwrap_err();

    assert!(error.to_string().contains("unfinished"), "{error}");
}

#[test]
fn returns_an_error_when_the_value_has_no_time_of_day() {
    assert!(thaidate::format("%H:%M", date(2026, 10, 10), Options::new()).is_err());
}

#[test]
#[should_panic(expected = "can't format")]
fn thai_format_panics_on_a_bad_format_like_dates_format() {
    let _ = date(2026, 10, 10).thai_format("%H");
}

#[test]
fn exposes_the_name_lists() {
    assert_eq!(LONG_MONTHS[9], "ตุลาคม");
    assert_eq!(
        thaidate::format("%-d %b %Y", date(2026, 10, 10), Options::new()).unwrap(),
        "10 ต.ค. 2569"
    );
}
