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
    test::run_script_and_error(vec![create("")], "out = relative_path", "out");
}

#[test]
fn run_single_arg() {
    test::run_script_and_error(vec![create("")], "out = relative_path /a/b", "out");
}

#[test]
fn run_child_path() {
    validate("out = relative_path /a/b/c/file.txt /a/b", "c/file.txt");
}

#[test]
fn run_parent_path() {
    validate("out = relative_path /a/b /a/b/c", "..");
}

#[test]
fn run_sibling_path() {
    validate(
        "out = relative_path /a/d/file.txt /a/b/c",
        "../../d/file.txt",
    );
}

#[test]
fn run_no_common_components() {
    validate("out = relative_path a/b c/d", "../../a/b");
}

#[test]
fn run_partial_component_name_is_not_common() {
    validate("out = relative_path /a/bc /a/b", "../bc");
}

#[test]
fn run_equal_paths() {
    validate("out = relative_path /a/b /a/b", ".");
    validate("out = relative_path a/b a/b", ".");
    validate("out = relative_path / /", ".");
}

#[test]
fn run_relative_paths() {
    validate("out = relative_path a/b/c a", "b/c");
    validate("out = relative_path a a/b", "..");
}

#[test]
fn run_dot_components() {
    validate("out = relative_path ./a/b ./a", "b");
    validate("out = relative_path a/./b a/b", ".");
    validate("out = relative_path a/.. .", ".");
}

#[test]
fn run_parent_components_inside_paths() {
    validate("out = relative_path a/b/../c a", "c");
    validate("out = relative_path a/b/c a/x/../b", "c");
    validate("out = relative_path /a/b/../../c /a", "../c");
}

#[test]
fn run_leading_parent_components() {
    validate("out = relative_path ../a/b ../a", "b");
    validate("out = relative_path ../a/b a", "../../a/b");
    validate("out = relative_path ../../a ../b", "../../a");
    validate("out = relative_path .. .", "..");
}

#[test]
fn run_base_with_more_leading_parent_components() {
    test::run_script_and_error(vec![create("")], "out = relative_path a/b ../a", "out");
    test::run_script_and_error(vec![create("")], "out = relative_path . ..", "out");
}

#[test]
fn run_absolute_and_relative_paths() {
    test::run_script_and_error(vec![create("")], "out = relative_path /a/b a", "out");
    test::run_script_and_error(vec![create("")], "out = relative_path a/b /a", "out");
}

#[test]
fn run_root_base_and_path() {
    validate("out = relative_path /a/b /", "a/b");
    validate("out = relative_path / /a", "..");
    validate("out = relative_path /../a /", "a");
}

#[test]
fn run_trailing_slashes() {
    validate("out = relative_path /a/b/ /a/", "b");
}

#[test]
fn run_empty_paths() {
    validate("out = relative_path \"\" a", "..");
    validate("out = relative_path a \"\"", "a");
    validate("out = relative_path \"\" \"\"", ".");
}
