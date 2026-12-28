use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = printf", "out");
}

#[test]
fn run_format() {
    test::run_script_and_validate(
        vec![create("")],
        "out = printf \"name=%s age=%d score=%.1f%%\" duck 5 9.26",
        CommandValidation::Match("out".to_string(), "name=duck age=5 score=9.3%".to_string()),
    );
}

#[test]
fn run_missing_argument() {
    test::run_script_and_error(vec![create("")], "out = printf \"%s %s\" only", "out");
}
