use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = date_format", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = date_format 0", "out");
}

#[test]
fn run_too_many_arguments() {
    test::run_script_and_error(vec![create("")], "out = date_format 0 %Y extra", "out");
}

#[test]
fn run_epoch() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_format 0 \"%Y-%m-%d %H:%M:%S\"",
        CommandValidation::Match("out".to_string(), "1970-01-01 00:00:00".to_string()),
    );
}

#[test]
fn run_known_timestamp() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_format 1700000000000 \"%Y-%m-%d %H:%M:%S\"",
        CommandValidation::Match("out".to_string(), "2023-11-14 22:13:20".to_string()),
    );
}

#[test]
fn run_negative_timestamp() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_format -1000 \"%Y-%m-%d %H:%M:%S\"",
        CommandValidation::Match("out".to_string(), "1969-12-31 23:59:59".to_string()),
    );
}

#[test]
fn run_date_only_format() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_format 1700000000000 %Y-%m-%d",
        CommandValidation::Match("out".to_string(), "2023-11-14".to_string()),
    );
}

#[test]
fn run_non_numeric_timestamp() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_format notanumber %Y-%m-%d",
        "out",
    );
}

#[test]
fn run_invalid_format() {
    test::run_script_and_error(vec![create("")], "out = date_format 0 %Q", "out");
}

#[test]
fn run_out_of_range_timestamp() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_format 9223372036854775807 %Y-%m-%d",
        "out",
    );
}
