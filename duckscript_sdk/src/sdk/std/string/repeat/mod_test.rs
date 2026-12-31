use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = repeat", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = repeat abc", "out");
}

#[test]
fn run_repeat() {
    test::run_script_and_validate(
        vec![create("")],
        "out = repeat ab 3",
        CommandValidation::Match("out".to_string(), "ababab".to_string()),
    );
}

#[test]
fn run_repeat_zero() {
    test::run_script_and_validate(
        vec![create("")],
        "out = repeat ab 0",
        CommandValidation::Match("out".to_string(), "".to_string()),
    );
}

#[test]
fn run_repeat_once() {
    test::run_script_and_validate(
        vec![create("")],
        "out = repeat ab 1",
        CommandValidation::Match("out".to_string(), "ab".to_string()),
    );
}

#[test]
fn run_non_numeric_count() {
    test::run_script_and_error(vec![create("")], "out = repeat ab xyz", "out");
}

#[test]
fn run_negative_count() {
    test::run_script_and_error(vec![create("")], "out = repeat ab -1", "out");
}

#[test]
fn run_count_too_big() {
    test::run_script_and_error(vec![create("")], "out = repeat ab 100001", "out");
}

#[test]
fn run_total_length_too_big() {
    test::run_script_and_error(vec![create("")], "out = repeat abcdefghij 100001", "out");
    test::run_script_and_error(vec![create("")], "out = repeat abcdefghijk 100000", "out");
}
