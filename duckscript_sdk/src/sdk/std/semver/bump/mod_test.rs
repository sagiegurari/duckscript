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
    test::run_script_and_error(vec![create("")], "out = semver_bump", "out");
}

#[test]
fn run_single_arg() {
    test::run_script_and_error(vec![create("")], "out = semver_bump 1.2.3", "out");
}

#[test]
fn run_invalid_version() {
    test::run_script_and_error(vec![create("")], "out = semver_bump abc_123 major", "out");
}

#[test]
fn run_invalid_bump_type() {
    test::run_script_and_error(vec![create("")], "out = semver_bump 1.2.3 banana", "out");
}

#[test]
fn run_bump_major() {
    validate("out = semver_bump 1.2.3 major", "2.0.0");
}

#[test]
fn run_bump_minor() {
    validate("out = semver_bump 1.2.3 minor", "1.3.0");
}

#[test]
fn run_bump_patch() {
    validate("out = semver_bump 1.2.3 patch", "1.2.4");
    validate("out = semver_bump 0.0.0 patch", "0.0.1");
}

#[test]
fn run_bump_clears_prerelease_and_build() {
    validate("out = semver_bump 1.2.3-alpha.1+build.5 major", "2.0.0");
    validate("out = semver_bump 1.2.3-alpha.1+build.5 minor", "1.3.0");
    validate("out = semver_bump 1.2.3-alpha.1+build.5 patch", "1.2.4");
}

#[test]
fn run_bump_type_is_case_insensitive() {
    validate("out = semver_bump 1.2.3 Major", "2.0.0");
}

#[test]
fn run_bump_overflow() {
    test::run_script_and_error(
        vec![create("")],
        "out = semver_bump 18446744073709551615.0.0 major",
        "out",
    );
    test::run_script_and_error(
        vec![create("")],
        "out = semver_bump 0.18446744073709551615.0 minor",
        "out",
    );
    test::run_script_and_error(
        vec![create("")],
        "out = semver_bump 0.0.18446744073709551615 patch",
        "out",
    );
}
