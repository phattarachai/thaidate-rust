# Thai dates and Thai ID validation for Laravel for Rust

[![Latest Version on crates.io](https://img.shields.io/crates/v/thaidate-laravel-rust.svg?style=flat-square)](https://crates.io/crates/thaidate-laravel-rust)
[![Tests](https://img.shields.io/github/actions/workflow/status/phattarachai/thaidate-rust/ci.yml?branch=main&label=tests&style=flat-square)](https://github.com/phattarachai/thaidate-rust/actions/workflows/ci.yml?query=branch%3Amain)
[![docs.rs](https://img.shields.io/docsrs/thaidate-laravel-rust?style=flat-square&logo=docs.rs)](https://docs.rs/thaidate-laravel-rust)
[![Rust Version](https://img.shields.io/crates/msrv/thaidate-laravel-rust?style=flat-square&label=rust&logo=rust&logoColor=white)](https://crates.io/crates/thaidate-laravel-rust)
![Laravel for Rust Version](https://img.shields.io/badge/laravel--rust-0.2%2B-FF2D20?style=flat-square&logo=laravel&logoColor=white)
[![Total Downloads](https://img.shields.io/crates/d/thaidate-laravel-rust.svg?style=flat-square)](https://crates.io/crates/thaidate-laravel-rust)

Thai dates and Thai ID numbers for [Laravel for Rust](https://laravel.com/rust): format Jiff dates with
Thai day and month names and Buddhist-era years (พ.ศ.), read Thai input such as `25/02/2564` or
`25 ก.พ. 2564` back into a date, work out the Thai government fiscal year, and validate Thai
national ID and tax ID numbers with a rule for `#[validate(...)]` that answers in Thai.

It ports two PHP packages, [phattarachai/thaidate](https://github.com/phattarachai/thaidate) and
[phattarachai/thai-id-card-validation](https://github.com/phattarachai/thai-id-card-validation), and
brings their test cases along.

- [Installation](#installation)
- [Formatting dates](#formatting-dates)
- [Thai digits and the Gregorian year](#thai-digits-and-the-gregorian-year)
- [Reading Thai dates from input](#reading-thai-dates-from-input)
- [Fiscal year (ปีงบประมาณ)](#fiscal-year)
- [Thai ID and tax ID validation](#thai-id-and-tax-id-validation)
- [In views](#in-views)
- [Testing](#testing)

## Installation

Requires Rust 1.99+ and `laravel-rust` 0.2 or later.

```sh
cargo add thaidate-laravel-rust
```

The library is imported as `thaidate`. Register the provider to get the view filters; the date
methods and the validation rule work without it:

```rust
use laravel::{Application, config::Env};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(thaidate::service_provider());
    })
    .create();

assert_eq!(app.config().section::<thaidate::Config>().timezone, "Asia/Bangkok");
```

The `minijinja` feature, on by default, adds the view filters. Turn default features off if the
application has no MiniJinja views.

## Formatting dates

`ThaiDate` adds Thai methods to the types `laravel::time` re-exports from Jiff: `ZonedDateTime`,
`Timestamp`, `civil::Date` and `civil::DateTime`. Formats use the same strftime directives as the
framework's `Dates::format()`:

- `%A` and `%a` write Thai day names: `พฤหัสบดี`, `พฤ.`
- `%B` and `%b` (or `%h`) write Thai month names: `กุมภาพันธ์`, `ก.พ.`
- `%Y`, `%y`, `%C`, `%G` and `%g` write Buddhist-era years: `2564`, `64`
- `%F`, `%x` and `%c` expand to Thai-style dates with a Buddhist-era year: `2564-02-25`,
  `25/02/2564`, `พฤ. 25 ก.พ. 2564 09:30:00`
- Every other directive, such as `%-d`, `%H:%M` or `%:z`, works as in Jiff, and text outside
  directives, Thai included, is written as it is. `%%` writes a `%`.

```rust
use laravel::time::civil::{date, datetime};
use thaidate::ThaiDate;

assert_eq!(date(2021, 2, 25).thai_format("%-d %B %Y"), "25 กุมภาพันธ์ 2564");
assert_eq!(date(2021, 2, 25).thai_format("%a %-d %b %y"), "พฤ. 25 ก.พ. 64");
assert_eq!(
    datetime(2026, 10, 10, 9, 5, 0, 0).thai_format("วัน%Aที่ %-d %B พ.ศ. %Y เวลา %H:%M น."),
    "วันเสาร์ที่ 10 ตุลาคม พ.ศ. 2569 เวลา 09:05 น."
);
```

A `ZonedDateTime` formats in its own timezone. A `Timestamp` formats in UTC, so convert it to Thai
time first:

```rust
use laravel::time::Timestamp;
use thaidate::ThaiDate;

let created_at: Timestamp = "2026-10-10T16:30:00Z".parse().unwrap();

assert_eq!(
    created_at.in_tz("Asia/Bangkok").unwrap().thai_format("%-d %b %Y %H:%M"),
    "10 ต.ค. 2569 23:30"
);
```

`thai_format()` panics on an invalid format, as `Dates::format()` does. `thaidate::format()` returns
an error instead, for formats that come from users or settings.

## Thai digits and the Gregorian year

Official letters often print numbers in Thai digits. Pass `Options`:

```rust
use laravel::time::civil::date;
use thaidate::{Options, ThaiDate};

let day = date(2026, 10, 10);

assert_eq!(
    day.thai_format_with("%-d %B พ.ศ. %Y", Options::new().thai_digits(true)),
    "๑๐ ตุลาคม พ.ศ. ๒๕๖๙"
);
assert_eq!(
    day.thai_format_with("%-d %B %Y", Options::new().buddhist_era(false)),
    "10 ตุลาคม 2026"
);
```

Only the numbers that come from the date change. Literal text in the format stays as written.

## Reading Thai dates from input

Users type dates in พ.ศ. `parse_date()`, `parse_datetime()` and `parse_zoned_datetime()` read them
back, the reverse of `thai_format()`:

```rust
use laravel::time::civil::{date, datetime};
use laravel::time::tz::TimeZone;

assert_eq!(thaidate::parse_date("%d/%m/%Y", "25/02/2564")?, date(2021, 2, 25));
assert_eq!(thaidate::parse_date("%-d %b %Y", "25 ก.พ. 2564")?, date(2021, 2, 25));
assert_eq!(thaidate::parse_date("%-d %b %y", "10 ต.ค. 69")?, date(2026, 10, 10));
assert_eq!(
    thaidate::parse_date("วัน%Aที่ %-d %B พ.ศ. %Y", "วันเสาร์ที่ 10 ตุลาคม พ.ศ. 2569")?,
    date(2026, 10, 10)
);
assert_eq!(
    thaidate::parse_datetime("%-d %B %Y %H:%M", "๑๐ ตุลาคม ๒๕๖๙ ๐๙:๐๕")?,
    datetime(2026, 10, 10, 9, 5, 0, 0)
);

let bangkok = TimeZone::get("Asia/Bangkok").unwrap();
let zoned = thaidate::parse_zoned_datetime("%d/%m/%Y %H:%M", "10/10/2569 23:30", bangkok)?;
assert_eq!(zoned.timestamp().to_string(), "2026-10-10T16:30:00Z");
# Ok::<(), thaidate::Error>(())
```

- `%Y` reads a Buddhist-era year, and `%y` a two-digit one as 25xx (`69` is 2569).
- `%B`, `%b`, `%A` and `%a` read Thai month and day names, long or short. English names work too.
  A day name has to match the date.
- Thai digits are accepted anywhere.
- A date that doesn't exist, such as `29/02/2568`, is an error, and so is input that doesn't match
  the format.
- The format needs a year, a month and a day. Unlike the PHP package, missing fields don't take
  today's date.

`thaidate::parse()` returns Jiff's `BrokenDownTime` for other cases, such as Gregorian input with
Thai month names (`Options::new().buddhist_era(false)`).

## <a id="fiscal-year"></a> Fiscal year (ปีงบประมาณ)

The Thai government fiscal year runs from 1 October to 30 September and is named after the year it
ends in, so 10 October 2569 falls in fiscal year 2570.

```rust
use laravel::time::civil::{date, datetime};
use thaidate::ThaiDate;

assert_eq!(date(2026, 10, 10).thai_fiscal_year(), 2570);
assert_eq!(date(2026, 9, 30).thai_fiscal_year(), 2569);
assert_eq!(date(2026, 10, 10).thai_fiscal_year_gregorian(), 2027);

let now = datetime(2027, 3, 15, 10, 0, 0, 0);
assert_eq!(now.start_of_thai_fiscal_year(), datetime(2026, 10, 1, 0, 0, 0, 0));
assert_eq!(now.end_of_thai_fiscal_year().to_string(), "2027-09-30T23:59:59.999999999");
```

On a `ZonedDateTime` the start and end keep its timezone, which is what a query over the current
fiscal year needs.

## Thai ID and tax ID validation

`ThaiId` is a `ValidationRule`. It checks the 13th digit against the first twelve, which is the same
check for a national ID card number and for a tax ID (a juristic person's starts with `0`). Dashes
and spaces between the digits are accepted, and the default message is Thai:
`รหัสบัตรประชาชนไม่ถูกต้อง`.

```rust
use thaidate::ThaiId;

#[derive(serde::Deserialize, laravel::validation::Validate)]
struct Customer {
    #[validate(required, ThaiId)]
    id_card: String,
    #[validate(ThaiId::message(":attribute ไม่ถูกต้อง"), label = "เลขประจำตัวผู้เสียภาษี")]
    tax_id: Option<String>,
}
```

`ThaiId::message()` replaces the message and fills in `:attribute`. Like every rule but `required`,
it skips missing and blank values, so add `required` when the number must be there.

It checks the check digit only. A random number with a correct check digit passes; it doesn't prove
the number was issued to anyone. Outside validation, and to store the number without dashes:

```rust
assert!(thaidate::is_valid_thai_id("1-7370-63686-01-3"));
assert!(!thaidate::is_valid_thai_id("1737063686012"));
assert_eq!(thaidate::normalize_thai_id("1 7370 63686 01 3").as_deref(), Some("1737063686013"));
```

## In views

With the provider registered, MiniJinja views get two filters. They read what the framework's `date`
filter reads (an ISO timestamp, a date, a date-time, or a Unix timestamp) and print nothing for
null:

```text
{{ order.created_at|thaidate }}                          → 10 ตุลาคม 2569
{{ order.created_at|thaidate("%A %-d %b %y %H:%M") }}    → เสาร์ 10 ต.ค. 69 23:30
{{ order.created_at|thaidate(thai_digits=true) }}        → ๑๐ ตุลาคม ๒๕๖๙
{{ order.created_at|thaidate(buddhist_era=false) }}      → 10 ตุลาคม 2026
{{ order.created_at|thaidate(tz="UTC") }}                → in UTC instead
{{ invoice.issued_at|thai_fiscal_year }}                 → 2570
```

The framework's `date` filter reads dates in UTC. These filters read them in `Asia/Bangkok`, since
that is the time a Thai reader expects. Set `THAIDATE_TIMEZONE`, or override it in `with_config`:

```rust
use laravel::{Application, config::Env};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(thaidate::service_provider());
    })
    .with_config(|config, _| {
        config.section_mut::<thaidate::Config>().timezone = "UTC".into();
    })
    .create();
# let _ = app;
```

A name that isn't an IANA timezone stops startup.

## Testing

```sh
cargo test --all-targets --all-features
cargo test --all-targets --no-default-features
cargo test --doc --all-features
```

The PHP packages' test cases live in `tests/format.rs`, `tests/parse.rs`, `tests/fiscal_year.rs`
and `tests/thai_id.rs`; `tests/provider.rs` covers the provider, its settings and the view filters.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).

## ผู้พัฒนา

พัฒนาและดูแลโดย [บริษัท ภัทรชัย อาร์ทิซาน จำกัด](https://phattarachai.dev) (Phattarachai Artisan)
บริษัทที่ปรึกษาและพัฒนาเว็บ ที่เรียนรู้และแบ่งปันกับชุมชน Laravel
แพ็กเกจนี้แบ่งปันให้ชุมชนนำไปใช้และต่อยอดได้อย่างอิสระ

ดูแพ็กเกจอื่นของเราได้ที่ [phattarachai.dev/open-source](https://phattarachai.dev/open-source)
