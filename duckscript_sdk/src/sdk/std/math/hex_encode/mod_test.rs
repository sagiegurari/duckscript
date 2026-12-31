use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = hex_encode", "out");
}

#[test]
fn run_valid() {
    test::run_script_and_validate(
        vec![create("")],
        "out = hex_encode 255",
        CommandValidation::Match("out".to_string(), "0xff".to_string()),
    );
}

#[test]
fn run_valid_string() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = hex_encode "hi""#,
        CommandValidation::Match("out".to_string(), "6869".to_string()),
    );
}

#[test]
fn run_valid_string_numeric() {
    test::run_script_and_validate(
        vec![create("")],
        "out = hex_encode --string 123",
        CommandValidation::Match("out".to_string(), "313233".to_string()),
    );
}
