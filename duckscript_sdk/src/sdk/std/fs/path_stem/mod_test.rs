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
    test::run_script_and_error(vec![create("")], "out = path_stem", "out");
}

#[test]
fn run_provided() {
    validate("out = path_stem ./target/_duckscript/file.txt", "file");
    validate("out = path_stem file.txt", "file");
}

#[test]
fn run_multiple_extensions() {
    validate("out = path_stem archive.tar.gz", "archive.tar");
}

#[test]
fn run_no_extension() {
    validate("out = path_stem file", "file");
    validate("out = path_stem dir.with.dot/file", "file");
}

#[test]
fn run_hidden_files() {
    validate("out = path_stem .gitignore", ".gitignore");
    validate("out = path_stem .hidden.txt", ".hidden");
}

#[test]
fn run_trailing_dot() {
    validate("out = path_stem file.", "file");
}

#[test]
fn run_no_file_name() {
    validate("out = path_stem ..", "");
    validate("out = path_stem /", "");
    validate("out = path_stem .", "");
    validate("out = path_stem \"\"", "");
}
