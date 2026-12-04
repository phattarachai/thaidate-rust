---
title: Introduction
weight: 1
---

This package brings two PHP packages to Laravel for Rust:

- [phattarachai/thaidate](https://github.com/phattarachai/thaidate): Thai day and month names,
  Buddhist-era years, Thai digits, the Thai government fiscal year, and reading Thai input back
  into a date.
- [phattarachai/thai-id-card-validation](https://github.com/phattarachai/thai-id-card-validation):
  the check-digit rule for Thai national ID and tax ID numbers.

Laravel for Rust 0.2 has no localization yet: validation messages are English, and its `date`
filter and `Dates::format()` print English month names with Gregorian years. This package fills
those gaps for Thai applications without waiting for the framework.

Differences from the PHP packages:

- Formats use strftime directives (`%-d %B %Y`), like `Dates::format()`, instead of PHP's `date()`
  letters (`j F Y`).
- Parsing needs a year, a month and a day; missing fields don't take today's date.
- A day name in parsed input has to match the date.
- The ID rule accepts dashes and spaces between the digits.
