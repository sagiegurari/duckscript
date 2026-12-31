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
fn run_empty_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = hex_encode """#,
        CommandValidation::Match("out".to_string(), "".to_string()),
    );
}

#[test]
fn run_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = hex_encode "hello world""#,
        CommandValidation::Match("out".to_string(), "68656c6c6f20776f726c64".to_string()),
    );
}

#[test]
fn run_utf8_text() {
    test::run_script_and_validate(
        vec![create("")],
        "out = hex_encode \"\u{05e9}\u{05dc}\u{05d5}\u{05dd}\"",
        CommandValidation::Match("out".to_string(), "d7a9d79cd795d79d".to_string()),
    );
}
