//! Thai national ID and tax ID numbers.

use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

/// Returns whether a Thai national ID or tax ID number is valid: 13 digits whose last digit is the
/// check digit of the first twelve.
///
/// Dashes and spaces between the digits are ignored, so `1-7370-63686-01-3` and
/// `1 7370 63686 01 3` pass. Any other character, Thai digits included, fails.
///
/// A juristic person's tax ID (เลขประจำตัวผู้เสียภาษีอากร, starting with `0`) uses the same check
/// digit, as does a person's, which is their ID card number.
///
/// It checks the check digit only. A random number with a correct check digit passes; it doesn't
/// prove the number was issued to anyone.
///
/// ```
/// assert!(thaidate::is_valid_thai_id("1737063686013"));
/// assert!(thaidate::is_valid_thai_id("1-7370-63686-01-3"));
/// assert!(!thaidate::is_valid_thai_id("1737063686012"));
/// ```
#[must_use]
pub fn is_valid_thai_id(value: &str) -> bool {
    normalize_thai_id(value).is_some()
}

/// Returns the 13 digits of a valid Thai ID or tax ID with dashes and spaces taken out, ready to
/// store, or `None` when the number isn't valid.
///
/// ```
/// assert_eq!(thaidate::normalize_thai_id("1-7370-63686-01-3").as_deref(), Some("1737063686013"));
/// assert_eq!(thaidate::normalize_thai_id("1-7370-63686-01-2"), None);
/// ```
#[must_use]
pub fn normalize_thai_id(value: &str) -> Option<String> {
    let digits: String = value.chars().filter(|c| *c != '-' && *c != ' ').collect();

    if digits.len() != 13 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    let numbers: Vec<u32> = digits.bytes().map(|byte| u32::from(byte - b'0')).collect();
    let sum: u32 = numbers[..12]
        .iter()
        .zip((2..=13).rev())
        .map(|(digit, weight)| digit * weight)
        .sum();

    ((11 - sum % 11) % 10 == numbers[12]).then_some(digits)
}

/// A validation rule for Thai national ID and tax ID numbers, for `#[validate(...)]`.
///
/// It accepts a string of 13 digits, with or without dashes and spaces, or a JSON number. Its
/// message defaults to Thai, `รหัสบัตรประชาชนไม่ถูกต้อง`.
///
/// ```
/// use thaidate::ThaiId;
///
/// #[derive(serde::Deserialize, laravel::validation::Validate)]
/// struct Customer {
///     #[validate(required, ThaiId)]
///     id_card: String,
///     #[validate(ThaiId::message("เลขประจำตัวผู้เสียภาษีไม่ถูกต้อง"))]
///     tax_id: Option<String>,
/// }
/// ```
///
/// Like every rule but `required`, it skips missing and blank values. Pair it with `required`
/// when the number must be there. Store the number through [`normalize_thai_id`] so it is saved
/// without dashes.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThaiId {
    message: Option<&'static str>,
}

/// `ThaiId` written on its own in `#[validate(...)]`, with the default message.
#[allow(non_upper_case_globals)]
pub const ThaiId: ThaiId = ThaiId { message: None };

impl ThaiId {
    /// The message used when none is given: `รหัสบัตรประชาชนไม่ถูกต้อง`.
    pub const DEFAULT_MESSAGE: &'static str = "รหัสบัตรประชาชนไม่ถูกต้อง";

    /// The rule with a message of your own. `:attribute` is replaced with the field's label.
    #[must_use]
    pub const fn message(message: &'static str) -> Self {
        Self {
            message: Some(message),
        }
    }
}

impl ValidationRule for ThaiId {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let valid = match field.value {
            Some(InputValue::String(text)) => is_valid_thai_id(text),
            Some(InputValue::Number(number)) => number
                .as_u64()
                .is_some_and(|number| is_valid_thai_id(&number.to_string())),
            _ => false,
        };

        if valid {
            Ok(())
        } else {
            Err(field.reject(self.message.unwrap_or(Self::DEFAULT_MESSAGE)))
        }
    }
}
