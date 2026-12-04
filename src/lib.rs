#![doc = include_str!("../README.md")]

mod error;
mod format;
mod id_card;
mod names;
mod parse;
mod thai_date;
#[cfg(feature = "minijinja")]
mod view;

use laravel::config::Section;
use laravel::time::tz::TimeZone;
use spatie_package_tools::Package;

pub use crate::error::Error;
pub use crate::format::{Options, format};
pub use crate::id_card::{ThaiId, is_valid_thai_id, normalize_thai_id};
pub use crate::names::{
    LONG_DAYS, LONG_MONTHS, SHORT_DAYS, SHORT_MONTHS, THAI_DIGITS, from_thai_digits, to_thai_digits,
};
pub use crate::parse::{parse, parse_date, parse_datetime, parse_zoned_datetime};
pub use crate::thai_date::ThaiDate;
#[cfg(feature = "minijinja")]
pub use crate::view::DEFAULT_FORMAT;

/// Package settings that applications can override during configuration.
#[derive(Clone, Debug, Section)]
pub struct Config {
    /// The timezone the `thaidate` and `thai_fiscal_year` view filters read dates in, unless a
    /// template passes `tz=`. Set with `THAIDATE_TIMEZONE`; defaults to `Asia/Bangkok`.
    #[env("THAIDATE_TIMEZONE", default = "Asia/Bangkok")]
    pub timezone: String,
}

impl Config {
    /// The configured timezone.
    ///
    /// # Errors
    ///
    /// Returns an error when the name isn't an IANA timezone, such as `Asia/Bangkok`.
    pub fn time_zone(&self) -> Result<TimeZone, laravel::time::Error> {
        TimeZone::get(&self.timezone)
    }
}

/// Registers the package with the application: its [`Config`] section and, with the default
/// `minijinja` feature, the `thaidate` and `thai_fiscal_year` view filters.
///
/// The [`ThaiId`](struct@ThaiId) rule and the [`ThaiDate`] methods work without the provider.
pub fn service_provider() -> Package {
    Package::new("thaidate")
        .config(|config, env| {
            config.discover(env!("CARGO_CRATE_NAME"), env);
        })
        .register(|app| {
            #[cfg(feature = "minijinja")]
            {
                // An invalid name falls back to UTC here; `boot` stops startup with the error.
                let zone = app
                    .config()
                    .section::<Config>()
                    .time_zone()
                    .unwrap_or(TimeZone::UTC);
                app.views()
                    .minijinja(move |environment| view::register(environment, &zone));
            }
            #[cfg(not(feature = "minijinja"))]
            let _ = app;
        })
        .boot(|app| async move {
            let config = app.config().section::<Config>();
            config.time_zone().map_err(|error| {
                laravel::Error::msg(format!(
                    "THAIDATE_TIMEZONE `{}` isn't a timezone, such as `Asia/Bangkok`: {error}",
                    config.timezone
                ))
            })?;
            Ok(())
        })
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
