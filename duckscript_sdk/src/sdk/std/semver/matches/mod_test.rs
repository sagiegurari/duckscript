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
    test::run_script_and_error(vec![create("")], "out = semver_matches", "out");
}

#[test]
fn run_single_arg() {
    test::run_script_and_error(vec![create("")], "out = semver_matches 1.2.3", "out");
}

#[test]
fn run_invalid_version() {
    test::run_script_and_error(
        vec![create("")],
        "out = semver_matches abc_123 ^1.2.3",
        "out",
    );
}

#[test]
fn run_invalid_requirement() {
    test::run_script_and_error(vec![create("")], "out = semver_matches 1.2.3 banana", "out");
    test::run_script_and_error(
        vec![create("")],
        "out = semver_matches 1.2.3 >=banana",
        "out",
    );
}

#[test]
fn run_caret_requirement() {
    validate("out = semver_matches 1.2.3 ^1.2.0", "true");
    validate("out = semver_matches 1.9.9 ^1.2.0", "true");
    validate("out = semver_matches 2.0.0 ^1.2.0", "false");
    validate("out = semver_matches 1.1.9 ^1.2.0", "false");
}

#[test]
fn run_bare_requirement_is_caret() {
    validate("out = semver_matches 1.5.0 1.2.3", "true");
    validate("out = semver_matches 2.0.0 1.2.3", "false");
}

#[test]
fn run_tilde_requirement() {
    validate("out = semver_matches 1.2.9 ~1.2.3", "true");
    validate("out = semver_matches 1.3.0 ~1.2.3", "false");
}

#[test]
fn run_exact_requirement() {
    validate("out = semver_matches 1.2.3 =1.2.3", "true");
    validate("out = semver_matches 1.2.4 =1.2.3", "false");
}

#[test]
fn run_wildcard_requirement() {
    validate("out = semver_matches 1.2.3 *", "true");
    validate("out = semver_matches 1.2.9 1.2.*", "true");
    validate("out = semver_matches 1.3.0 1.2.*", "false");
}

#[test]
fn run_multiple_comparators() {
    validate("out = semver_matches 1.5.0 >=1.2.0, <2.0.0", "true");
    validate("out = semver_matches 2.0.0 >=1.2.0, <2.0.0", "false");
    validate("out = semver_matches 1.1.0 >=1.2.0, <2.0.0", "false");
}

#[test]
fn run_prerelease() {
    validate("out = semver_matches 1.2.3-alpha ^1.2.0", "false");
    validate("out = semver_matches 1.2.3-alpha >=1.2.3-alpha", "true");
    validate("out = semver_matches 1.2.4-alpha >=1.2.3-alpha", "false");
}
