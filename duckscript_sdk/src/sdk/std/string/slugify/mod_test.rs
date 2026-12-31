use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = slugify", "out");
}

#[test]
fn run_empty_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = slugify """#,
        CommandValidation::Match("out".to_string(), "".to_string()),
    );
}

#[test]
fn run_text() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = slugify "Hello, World!""#,
        CommandValidation::Match("out".to_string(), "hello-world".to_string()),
    );
}

#[test]
fn run_collapse_and_trim() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = slugify "  --Hello   World--  ""#,
        CommandValidation::Match("out".to_string(), "hello-world".to_string()),
    );
}

#[test]
fn run_digits_and_underscores() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = slugify "Version 2_0 Final""#,
        CommandValidation::Match("out".to_string(), "version-2-0-final".to_string()),
    );
}

#[test]
fn run_only_punctuation() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = slugify "!!!""#,
        CommandValidation::Match("out".to_string(), "".to_string()),
    );
}

#[test]
fn run_already_slug() {
    test::run_script_and_validate(
        vec![create("")],
        "out = slugify hello-world",
        CommandValidation::Match("out".to_string(), "hello-world".to_string()),
    );
}
