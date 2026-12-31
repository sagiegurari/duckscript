use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = regex_replace", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = regex_replace abc", "out");
}

#[test]
fn run_two_arguments() {
    test::run_script_and_error(vec![create("")], "out = regex_replace abc abc", "out");
}

#[test]
fn run_replace_all() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_replace "abc 123 def 456" "\\d+" X"#,
        CommandValidation::Match("out".to_string(), "abc X def X".to_string()),
    );
}

#[test]
fn run_replace_capture_groups() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_replace "2026-12-31" "(\\d+)-(\\d+)-(\\d+)" "$3/$2/$1""#,
        CommandValidation::Match("out".to_string(), "31/12/2026".to_string()),
    );
}

#[test]
fn run_replace_named_group() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_replace "abc123" "(?P<letters>[a-z]+)(\\d+)" "$letters!""#,
        CommandValidation::Match("out".to_string(), "abc!".to_string()),
    );
}

#[test]
fn run_replace_no_match() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = regex_replace abc "\\d+" X"#,
        CommandValidation::Match("out".to_string(), "abc".to_string()),
    );
}

#[test]
fn run_invalid_pattern() {
    test::run_script_and_error(vec![create("")], r#"out = regex_replace abc "(" X"#, "out");
}
