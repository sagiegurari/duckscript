use super::*;
use crate::test;
use crate::test::CommandValidation;

fn validate(script: &str, expected: &str) {
    test::run_script_and_validate(
        vec![create("")],
        script,
        CommandValidation::Match("out".to_string(), expected.to_string()),
    );
}

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = semver_compare", "out");
}

#[test]
fn run_single_arg() {
    test::run_script_and_error(vec![create("")], "out = semver_compare 1.2.3", "out");
}

#[test]
fn run_invalid_args() {
    test::run_script_and_error(
        vec![create("")],
        "out = semver_compare abc_123 1.2.3",
        "out",
    );
    test::run_script_and_error(
        vec![create("")],
        "out = semver_compare 1.2.3 abc_123",
        "out",
    );
}

#[test]
fn run_older() {
    validate("out = semver_compare 1.2.3 2.2.3", "-1");
    validate("out = semver_compare 2.0.0 10.0.0", "-1");
}

#[test]
fn run_equal() {
    validate("out = semver_compare 1.2.3 1.2.3", "0");
}

#[test]
fn run_newer() {
    validate("out = semver_compare 2.2.3 1.2.3", "1");
    validate("out = semver_compare 1.10.0 1.9.0", "1");
}

#[test]
fn run_prerelease() {
    validate("out = semver_compare 1.0.0-alpha 1.0.0", "-1");
    validate("out = semver_compare 1.0.0 1.0.0-alpha", "1");
    validate("out = semver_compare 1.0.0-alpha 1.0.0-alpha.1", "-1");
    validate("out = semver_compare 1.0.0-alpha.1 1.0.0-alpha.beta", "-1");
}

#[test]
fn run_build_metadata_is_ignored() {
    validate("out = semver_compare 1.2.3+build.1 1.2.3", "0");
    validate("out = semver_compare 1.2.3+build.1 1.2.3+build.2", "0");
}
