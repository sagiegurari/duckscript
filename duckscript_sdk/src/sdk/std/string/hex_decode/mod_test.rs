use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = hex_decode", "out");
}

#[test]
fn run_empty_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = hex_decode """#,
        CommandValidation::Match("out".to_string(), "".to_string()),
    );
}

#[test]
fn run_lowercase() {
    test::run_script_and_validate(
        vec![create("")],
        "out = hex_decode 68656c6c6f20776f726c64",
        CommandValidation::Match("out".to_string(), "hello world".to_string()),
    );
}

#[test]
fn run_uppercase() {
    test::run_script_and_validate(
        vec![create("")],
        "out = hex_decode 68656C6C6F",
        CommandValidation::Match("out".to_string(), "hello".to_string()),
    );
}

#[test]
fn run_utf8_text() {
    test::run_script_and_validate(
        vec![create("")],
        "out = hex_decode d7a9d79cd795d79d",
        CommandValidation::Match(
            "out".to_string(),
            "\u{05e9}\u{05dc}\u{05d5}\u{05dd}".to_string(),
        ),
    );
}

#[test]
fn run_odd_length() {
    test::run_script_and_error(vec![create("")], "out = hex_decode 686", "out");
}

#[test]
fn run_invalid_character() {
    test::run_script_and_error(vec![create("")], "out = hex_decode 68zz", "out");
}

#[test]
fn run_invalid_utf8() {
    test::run_script_and_error(vec![create("")], "out = hex_decode ffff", "out");
}
