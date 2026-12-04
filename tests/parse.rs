//! Ported from phattarachai/thaidate's ParseTest.php. PHP's `createFromThaiFormat()` fills fields
//! the format doesn't hold with today's date; these functions need a year, month and day instead.

use laravel::time::ZonedDateTime;
use laravel::time::civil::{date, datetime};
use laravel::time::tz::TimeZone;
use thaidate::{Options, ThaiDate, parse_date, parse_datetime, parse_zoned_datetime};

#[test]
fn reads_a_buddhist_era_date() {
    assert_eq!(
        parse_datetime("%d/%m/%Y", "10/10/2569").unwrap(),
        datetime(2026, 10, 10, 0, 0, 0, 0)
    );
    assert_eq!(
        parse_date("%d/%m/%Y", "25/02/2564").unwrap(),
        date(2021, 2, 25)
    );
}

#[test]
fn reads_thai_month_and_day_names_long_or_short() {
    let cases = [
        ("%-d %B %Y", "10 ตุลาคม 2569"),
        ("%-d %b %y", "10 ต.ค. 69"),
        ("%A %-d %B %Y", "เสาร์ 10 ตุลาคม 2569"),
        ("%a %-d %b %Y", "ส. 10 ต.ค. 2569"),
        ("วัน%Aที่ %-d %B พ.ศ. %Y", "วันเสาร์ที่ 10 ตุลาคม พ.ศ. 2569"),
        ("%a %-d %b พ.ศ. %Y", "ส. 10 ต.ค. พ.ศ. 2569"),
        // English names still work.
        ("%a %-d %b %Y", "Sat 10 Oct 2569"),
        ("%A %-d %B %Y", "saturday 10 october 2569"),
    ];

    for (format, input) in cases {
        assert_eq!(
            parse_date(format, input).unwrap(),
            date(2026, 10, 10),
            "{format} / {input}"
        );
    }
}

#[test]
fn reads_the_short_month_from_the_task_example() {
    assert_eq!(
        parse_date("%-d %b %Y", "25 ก.พ. 2564").unwrap(),
        date(2021, 2, 25)
    );
}

#[test]
fn reads_thai_digits() {
    assert_eq!(
        parse_datetime("%-d %B %Y %H:%M", "๑๐ ตุลาคม ๒๕๖๙ ๐๙:๐๕").unwrap(),
        datetime(2026, 10, 10, 9, 5, 0, 0)
    );
}

#[test]
fn accepts_29_february_in_a_buddhist_era_leap_year() {
    assert_eq!(
        parse_date("%d/%m/%Y", "29/02/2567").unwrap(),
        date(2024, 2, 29)
    );
}

#[test]
fn rejects_a_date_that_does_not_exist() {
    // 2568 is divisible by four, but it is 2025, which isn't a leap year.
    assert!(parse_date("%d/%m/%Y", "29/02/2568").is_err());
}

#[test]
fn rejects_a_month_name_it_does_not_know() {
    assert!(parse_date("%-d %B %Y", "10 ตุลา 2569").is_err());
}

#[test]
fn rejects_a_value_that_does_not_match_the_format() {
    assert!(parse_date("%d/%m/%Y", "10 ตุลาคม 2569").is_err());
}

#[test]
fn rejects_a_day_name_that_does_not_match_the_date() {
    assert!(parse_date("%A %-d %B %Y", "อาทิตย์ 10 ตุลาคม 2569").is_err());
}

#[test]
fn uses_the_timezone_it_is_given() {
    let zoned = parse_zoned_datetime(
        "%d/%m/%Y %H:%M",
        "10/10/2569 23:30",
        TimeZone::get("Asia/Bangkok").unwrap(),
    )
    .unwrap();

    assert_eq!(zoned.time_zone().iana_name(), Some("Asia/Bangkok"));
    assert_eq!(zoned.timestamp().to_string(), "2026-10-10T16:30:00Z");
}

#[test]
fn uses_a_timezone_written_in_the_value() {
    for (input, offset) in [
        ("10/10/2569 09:00 +07:00", "+07:00"),
        ("10/10/2569 09:00 -00:30", "-00:30"),
    ] {
        let zoned = parse_zoned_datetime("%d/%m/%Y %H:%M %:z", input, TimeZone::UTC).unwrap();

        assert_eq!(zoned.strftime("%:z").to_string(), offset, "{input}");
    }
}

#[test]
fn rejects_a_time_that_does_not_exist() {
    assert!(parse_datetime("%d/%m/%Y %H:%M", "10/10/2569 25:00").is_err());
}

#[test]
fn round_trips_with_thai_format() {
    let moment = datetime(2026, 10, 10, 9, 5, 0, 0);
    let format = "%A %-d %B %Y %H:%M";

    assert_eq!(
        parse_datetime(format, &moment.thai_format(format)).unwrap(),
        moment
    );

    let zoned: ZonedDateTime = "2026-10-10T09:05[Asia/Bangkok]".parse().unwrap();
    assert_eq!(
        parse_zoned_datetime(
            format,
            &zoned.thai_format(format),
            zoned.time_zone().clone()
        )
        .unwrap(),
        zoned
    );
}

#[test]
fn reads_gregorian_years_when_the_buddhist_era_is_off() {
    let parsed = thaidate::parse(
        "%-d %B %Y",
        "10 ตุลาคม 2026",
        Options::new().buddhist_era(false),
    )
    .unwrap();

    assert_eq!(parsed.to_date().unwrap(), date(2026, 10, 10));
}

#[test]
fn reads_a_two_digit_buddhist_era_year_as_25xx() {
    assert_eq!(
        parse_date("%d/%m/%y", "25/02/64").unwrap(),
        date(2021, 2, 25)
    );
    assert_eq!(
        parse_date("%d/%m/%y", "01/01/00").unwrap(),
        date(1957, 1, 1)
    );
    assert_eq!(
        parse_date("%d/%m/%y", "01/01/99").unwrap(),
        date(2056, 1, 1)
    );
}

#[test]
fn reads_composite_directives_in_the_buddhist_era() {
    assert_eq!(parse_date("%x", "25/02/2564").unwrap(), date(2021, 2, 25));
    assert_eq!(parse_date("%F", "2564-02-25").unwrap(), date(2021, 2, 25));
}

#[test]
fn reads_names_next_to_literal_percent_signs() {
    assert_eq!(
        parse_date("%% %-d %B %Y", "% 10 ตุลาคม 2569").unwrap(),
        date(2026, 10, 10)
    );
}
