use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = pad_start", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = pad_start abc", "out");
}

#[test]
fn run_pad_char() {
    test::run_script_and_validate(
        vec![create("")],
        "out = pad_start 42 5 0",
        CommandValidation::Match("out".to_string(), "00042".to_string()),
    );
}

#[test]
fn run_default_pad_char() {
    test::run_script_and_validate(
        vec![create("")],
        r#"out = pad_start "hi" 4"#,
        CommandValidation::Match("out".to_string(), "  hi".to_string()),
    );
}

#[test]
fn run_already_longer() {
    test::run_script_and_validate(
        vec![create("")],
        "out = pad_start abcdef 3 0",
        CommandValidation::Match("out".to_string(), "abcdef".to_string()),
    );
}

#[test]
fn run_exact_length() {
    test::run_script_and_validate(
        vec![create("")],
        "out = pad_start abc 3 0",
        CommandValidation::Match("out".to_string(), "abc".to_string()),
    );
}

#[test]
fn run_non_numeric_length() {
    test::run_script_and_error(vec![create("")], "out = pad_start abc xyz 0", "out");
}

#[test]
fn run_negative_length() {
    test::run_script_and_error(vec![create("")], "out = pad_start abc -1 0", "out");
}

#[test]
fn run_length_too_big() {
    test::run_script_and_error(vec![create("")], "out = pad_start abc 1000001 0", "out");
}

#[test]
fn run_multi_char_pad() {
    test::run_script_and_error(vec![create("")], "out = pad_start abc 5 00", "out");
}

#[test]
fn run_empty_pad() {
    test::run_script_and_error(vec![create("")], r#"out = pad_start abc 5 """#, "out");
}
