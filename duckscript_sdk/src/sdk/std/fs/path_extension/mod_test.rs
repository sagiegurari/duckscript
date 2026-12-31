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
fn run_no_path_provided() {
    test::run_script_and_error(vec![create("")], "out = path_extension", "out");
}

#[test]
fn run_provided() {
    validate("out = path_extension ./target/_duckscript/file.txt", "txt");
    validate("out = path_extension file.txt", "txt");
}

#[test]
fn run_multiple_extensions() {
    validate("out = path_extension archive.tar.gz", "gz");
}

#[test]
fn run_no_extension() {
    validate("out = path_extension file", "");
    validate("out = path_extension ./dir/file", "");
    validate("out = path_extension dir.with.dot/file", "");
}

#[test]
fn run_hidden_files() {
    validate("out = path_extension .gitignore", "");
    validate("out = path_extension .hidden.txt", "txt");
}

#[test]
fn run_trailing_dot() {
    validate("out = path_extension file.", "");
}

#[test]
fn run_extension_case_is_preserved() {
    validate("out = path_extension file.TXT", "TXT");
}

#[test]
fn run_no_file_name() {
    validate("out = path_extension ..", "");
    validate("out = path_extension /", "");
    validate("out = path_extension \"\"", "");
}
