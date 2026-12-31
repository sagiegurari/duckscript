use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = regex_match", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = regex_match abc", "out");
}

#[test]
fn run_match() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_match abc123 "\\d+""#,
        CommandValidation::Match("out".to_string(), "true".to_string()),
    );
}

#[test]
fn run_no_match() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_match abc "\\d+""#,
        CommandValidation::Match("out".to_string(), "false".to_string()),
    );
}

#[test]
fn run_anchored_match() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_match abc123 "^[a-z]+[0-9]+$""#,
        CommandValidation::Match("out".to_string(), "true".to_string()),
    );
}

#[test]
fn run_invalid_pattern() {
    test::run_script_and_error(vec![create("")], r#"out = regex_match abc "(""#, "out");
}
