//! Ported from phattarachai/thai-id-card-validation's ThaiIdCardTest.php and
//! ThaiIdCardRuleTest.php. Unlike the PHP package, dashes and spaces between the digits pass.

use laravel::validation::{Rule, Rules, Validate, ValidationError};
use serde::Deserialize;
use serde_json::{Value, json};
use thaidate::{ThaiId, is_valid_thai_id, normalize_thai_id};

#[test]
fn passes_a_valid_number() {
    for value in [
        "9791910872358",
        "1005141246335",
        // The check digit wraps 10 to 0.
        "1000000000050",
        "1737063686013",
        // A juristic person's tax ID starts with 0.
        "0105536112014",
    ] {
        assert!(is_valid_thai_id(value), "{value}");
    }
}

#[test]
fn passes_dashes_and_spaces_between_the_digits() {
    for value in [
        "1-7370-63686-01-3",
        "1 7370 63686 01 3",
        "9 7919 10872 35 8",
        "0-1055-36112-01-4",
    ] {
        assert!(is_valid_thai_id(value), "{value}");
    }
    assert_eq!(
        normalize_thai_id("1-7370-63686-01-3").as_deref(),
        Some("1737063686013")
    );
}

#[test]
fn fails_a_number_whose_check_digit_is_wrong() {
    assert!(!is_valid_thai_id("9791910872359"));
    assert_eq!(normalize_thai_id("9791910872359"), None);
}

#[test]
fn fails_anything_that_is_not_exactly_13_digits() {
    for value in [
        "abcdefghijkl1",
        "979191087235a",
        "9791910872358\n",
        "+979191087235",
        "๙๗๙๑๙๑๐๘๗๒๓๕๘",
        "979191087235",
        "97919108723580",
        "",
        "-979191087235",
        "9791910872358.0",
        "1/7370/63686/01/3",
    ] {
        assert!(!is_valid_thai_id(value), "{value:?}");
    }
}

async fn errors(rules: Rules, input: Value) -> Value {
    match rules.validate(input.as_object().unwrap()).await {
        Ok(()) => json!({}),
        Err(ValidationError::Invalid(errors)) => serde_json::to_value(errors).unwrap(),
        Err(error) => panic!("validation failed to run: {error}"),
    }
}

fn rules() -> Rules {
    Rules::new().field("id_card", [Rule::custom(ThaiId)])
}

#[tokio::test]
async fn the_rule_passes_a_valid_number_as_text_or_a_json_number() {
    assert_eq!(
        errors(rules(), json!({"id_card": "9791910872358"})).await,
        json!({})
    );
    assert_eq!(
        errors(rules(), json!({"id_card": 9_791_910_872_358_u64})).await,
        json!({})
    );
    assert_eq!(
        errors(rules(), json!({"id_card": "9-7919-10872-35-8"})).await,
        json!({})
    );
}

#[tokio::test]
async fn the_rule_fails_an_invalid_number_with_the_thai_default_message() {
    for value in [
        json!("9791910872359"),
        json!("abcdefghijkl1"),
        json!(["9791910872358"]),
        json!(true),
        json!(9_791_910_872_358.0),
    ] {
        assert_eq!(
            errors(rules(), json!({ "id_card": value })).await,
            json!({"id_card": ["รหัสบัตรประชาชนไม่ถูกต้อง"]}),
            "{value}"
        );
    }
}

#[tokio::test]
async fn the_rule_skips_a_missing_value_unless_the_field_is_required() {
    assert_eq!(errors(rules(), json!({})).await, json!({}));
    assert_eq!(
        errors(
            Rules::new().field("id_card", [Rule::required(), Rule::custom(ThaiId)]),
            json!({})
        )
        .await,
        json!({"id_card": ["The id card field is required."]})
    );
}

#[tokio::test]
async fn the_rule_uses_the_message_passed_to_it() {
    let rules = Rules::new().field(
        "id_card",
        [Rule::custom(ThaiId::message(":attribute ไม่ถูกต้อง"))],
    );

    assert_eq!(
        errors(rules, json!({"id_card": "9791910872359"})).await,
        json!({"id_card": ["id card ไม่ถูกต้อง"]})
    );
}

#[tokio::test]
async fn the_rule_takes_a_message_attached_to_it() {
    let rules = Rules::new().field("id_card", [Rule::custom(ThaiId).message("from messages")]);

    assert_eq!(
        errors(rules, json!({"id_card": "9791910872359"})).await,
        json!({"id_card": ["from messages"]})
    );
}

#[derive(Debug, Deserialize, Validate)]
struct Customer {
    #[validate(required, ThaiId, label = "เลขบัตรประชาชน")]
    id_card: String,
    #[validate(ThaiId::message("เลขประจำตัวผู้เสียภาษีไม่ถูกต้อง"))]
    tax_id: Option<String>,
}

#[tokio::test]
async fn the_rule_works_inside_validate_attributes() {
    let valid = json!({"id_card": "1-7370-63686-01-3", "tax_id": "0105536112014"});
    assert!(
        Customer::declared_rules()
            .validate(valid.as_object().unwrap())
            .await
            .is_ok()
    );

    let invalid = json!({"id_card": "1737063686012", "tax_id": "0105536112015"});
    assert_eq!(
        errors(Customer::declared_rules(), invalid).await,
        json!({
            "id_card": ["รหัสบัตรประชาชนไม่ถูกต้อง"],
            "tax_id": ["เลขประจำตัวผู้เสียภาษีไม่ถูกต้อง"],
        })
    );
}
