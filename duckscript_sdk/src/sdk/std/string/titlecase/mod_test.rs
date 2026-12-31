use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = titlecase", "out");
}

#[test]
fn run_empty_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = titlecase """#,
        CommandValidation::Match("out".to_string(), "".to_string()),
    );
}

#[test]
fn run_lowercase_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = titlecase "hello world""#,
        CommandValidation::Match("out".to_string(), "Hello World".to_string()),
    );
}

#[test]
fn run_uppercase_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = titlecase "HELLO WORLD""#,
        CommandValidation::Match("out".to_string(), "Hello World".to_string()),
    );
}

#[test]
fn run_mixed_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = titlecase "hELLo   wORLD""#,
        CommandValidation::Match("out".to_string(), "Hello   World".to_string()),
    );
}

#[test]
fn run_apostrophe_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = titlecase "DON'T STOP""#,
        CommandValidation::Match("out".to_string(), "Don't Stop".to_string()),
    );
}
