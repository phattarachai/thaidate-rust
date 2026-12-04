//! Thai month and day names, and Thai digits.

use laravel::time::Weekday;

/// Thai month names, January first: `มกราคม` … `ธันวาคม`.
pub const LONG_MONTHS: [&str; 12] = [
    "มกราคม",
    "กุมภาพันธ์",
    "มีนาคม",
    "เมษายน",
    "พฤษภาคม",
    "มิถุนายน",
    "กรกฎาคม",
    "สิงหาคม",
    "กันยายน",
    "ตุลาคม",
    "พฤศจิกายน",
    "ธันวาคม",
];

/// Abbreviated Thai month names, January first: `ม.ค.` … `ธ.ค.`.
pub const SHORT_MONTHS: [&str; 12] = [
    "ม.ค.",
    "ก.พ.",
    "มี.ค.",
    "เม.ย.",
    "พ.ค.",
    "มิ.ย.",
    "ก.ค.",
    "ส.ค.",
    "ก.ย.",
    "ต.ค.",
    "พ.ย.",
    "ธ.ค.",
];

/// Thai day names, Sunday first: `อาทิตย์` … `เสาร์`.
pub const LONG_DAYS: [&str; 7] = ["อาทิตย์", "จันทร์", "อังคาร", "พุธ", "พฤหัสบดี", "ศุกร์", "เสาร์"];

/// Abbreviated Thai day names, Sunday first: `อา.` … `ส.`.
pub const SHORT_DAYS: [&str; 7] = ["อา.", "จ.", "อ.", "พ.", "พฤ.", "ศ.", "ส."];

/// Thai digits, indexed by their value: `๐` … `๙`.
pub const THAI_DIGITS: [char; 10] = ['๐', '๑', '๒', '๓', '๔', '๕', '๖', '๗', '๘', '๙'];

pub(crate) const ENGLISH_MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub(crate) const ENGLISH_DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// Replaces ASCII digits with Thai digits, leaving every other character as it is.
///
/// ```
/// assert_eq!(thaidate::to_thai_digits("10/10/2569"), "๑๐/๑๐/๒๕๖๙");
/// ```
#[must_use]
pub fn to_thai_digits(text: &str) -> String {
    text.chars()
        .map(|c| {
            c.to_digit(10)
                .map_or(c, |digit| THAI_DIGITS[digit as usize])
        })
        .collect()
}

/// Replaces Thai digits with ASCII digits, leaving every other character as it is.
///
/// ```
/// assert_eq!(thaidate::from_thai_digits("๑๐ ตุลาคม ๒๕๖๙"), "10 ตุลาคม 2569");
/// ```
#[must_use]
pub fn from_thai_digits(text: &str) -> String {
    text.chars()
        .map(|c| {
            THAI_DIGITS
                .iter()
                .position(|&thai| thai == c)
                .map_or(c, |digit| char::from(b'0' + digit as u8))
        })
        .collect()
}

pub(crate) fn day_index(weekday: Weekday) -> usize {
    weekday.to_sunday_zero_offset() as usize
}
