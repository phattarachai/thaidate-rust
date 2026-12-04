# Changelog

All notable changes to `thaidate-laravel-rust` are documented in this file.

## 0.2.0 - 2026-12-04

- The `ThaiId` rule, `is_valid_thai_id()` and `normalize_thai_id()` moved to their own crate,
  [thai-id-card-validation-laravel-rust](https://crates.io/crates/thai-id-card-validation-laravel-rust).
  0.1.0 has been yanked.

## 0.1.0 - 2026-12-04

- Thai date formatting for Jiff types with strftime directives, Buddhist-era years and Thai digits.
- Parsing Thai dates, with Thai month and day names and Thai digits.
- The Thai government fiscal year and its start and end.
- The `ThaiId` validation rule for Thai national ID and tax ID numbers, with a Thai default message.
- The `thaidate` and `thai_fiscal_year` MiniJinja filters.
