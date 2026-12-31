use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = date_add", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = date_add 0", "out");
}

#[test]
fn run_two_arguments() {
    test::run_script_and_error(vec![create("")], "out = date_add 0 1", "out");
}

#[test]
fn run_too_many_arguments() {
    test::run_script_and_error(vec![create("")], "out = date_add 0 1 days extra", "out");
}

#[test]
fn run_ms() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 1000 500 ms",
        CommandValidation::Match("out".to_string(), "1500".to_string()),
    );
}

#[test]
fn run_seconds() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 0 90 seconds",
        CommandValidation::Match("out".to_string(), "90000".to_string()),
    );
}

#[test]
fn run_minutes() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 0 2 minutes",
        CommandValidation::Match("out".to_string(), "120000".to_string()),
    );
}

#[test]
fn run_hours() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 1700000000000 -2 hours",
        CommandValidation::Match("out".to_string(), "1699992800000".to_string()),
    );
}

#[test]
fn run_days() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 1700000000000 1 days",
        CommandValidation::Match("out".to_string(), "1700086400000".to_string()),
    );
}

#[test]
fn run_weeks() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 0 1 weeks",
        CommandValidation::Match("out".to_string(), "604800000".to_string()),
    );
}

#[test]
fn run_negative_amount_before_epoch() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_add 0 -1 days",
        CommandValidation::Match("out".to_string(), "-86400000".to_string()),
    );
}

#[test]
fn run_invalid_unit() {
    test::run_script_and_error(vec![create("")], "out = date_add 0 1 months", "out");
}

#[test]
fn run_non_numeric_timestamp() {
    test::run_script_and_error(vec![create("")], "out = date_add notanumber 1 days", "out");
}

#[test]
fn run_non_numeric_amount() {
    test::run_script_and_error(vec![create("")], "out = date_add 0 notanumber days", "out");
}

#[test]
fn run_overflow() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_add 9223372036854775807 1 ms",
        "out",
    );
}
