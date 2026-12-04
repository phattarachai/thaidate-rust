---
title: Introduction
weight: 1
---

This package brings [phattarachai/thaidate](https://github.com/phattarachai/thaidate) to Laravel
for Rust: Thai day and month names, Buddhist-era years, Thai digits, the Thai government fiscal
year, and reading Thai input back into a date.

For Thai national ID and tax ID validation, see
[thai-id-card-validation-laravel-rust](https://crates.io/crates/thai-id-card-validation-laravel-rust).

Laravel for Rust 0.2 has no localization yet: its `date`
filter and `Dates::format()` print English month names with Gregorian years. This package fills
those gaps for Thai applications without waiting for the framework.

Differences from the PHP packages:

- Formats use strftime directives (`%-d %B %Y`), like `Dates::format()`, instead of PHP's `date()`
  letters (`j F Y`).
- Parsing needs a year, a month and a day; missing fields don't take today's date.
- A day name in parsed input has to match the date.
