use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = date_parse", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = date_parse 2023-11-14", "out");
}

#[test]
fn run_too_many_arguments() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_parse 2023-11-14 %Y-%m-%d extra",
        "out",
    );
}

#[test]
fn run_date_and_time() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_parse \"2023-11-14 22:13:20\" \"%Y-%m-%d %H:%M:%S\"",
        CommandValidation::Match("out".to_string(), "1700000000000".to_string()),
    );
}

#[test]
fn run_date_only_is_midnight_utc() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_parse 2023-11-14 %Y-%m-%d",
        CommandValidation::Match("out".to_string(), "1699920000000".to_string()),
    );
}

#[test]
fn run_epoch() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_parse \"1970-01-01 00:00:00\" \"%Y-%m-%d %H:%M:%S\"",
        CommandValidation::Match("out".to_string(), "0".to_string()),
    );
}

#[test]
fn run_before_epoch() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_parse \"1969-12-31 23:59:59\" \"%Y-%m-%d %H:%M:%S\"",
        CommandValidation::Match("out".to_string(), "-1000".to_string()),
    );
}

#[test]
fn run_with_timezone_offset() {
    test::run_script_and_validate(
        vec![create("")],
        "out = date_parse \"2023-11-14T23:13:20+01:00\" \"%Y-%m-%dT%H:%M:%S%:z\"",
        CommandValidation::Match("out".to_string(), "1700000000000".to_string()),
    );
}

#[test]
fn run_invalid_date() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_parse 2023-02-30 %Y-%m-%d",
        "out",
    );
}

#[test]
fn run_mismatched_format() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_parse 2023-11-14 %d/%m/%Y",
        "out",
    );
}

#[test]
fn run_invalid_format() {
    test::run_script_and_error(vec![create("")], "out = date_parse 2023-11-14 %Q", "out");
}

#[test]
fn run_time_only() {
    test::run_script_and_error(
        vec![create("")],
        "out = date_parse 22:13:20 %H:%M:%S",
        "out",
    );
}
