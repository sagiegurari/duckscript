use super::*;
use crate::sdk::std::collections::array;
use crate::test;
use crate::test::CommandValidation;
use crate::utils::state::get_handles_sub_state;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = array_map", "out");
}

#[test]
fn run_only_handle() {
    test::run_script_and_error(vec![create("")], "out = array_map handle", "out");
}

#[test]
fn run_missing_value() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_map ${handle} --prefix",
        "out",
    );
}

#[test]
fn run_unknown_transform() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_map ${handle} --bogus",
        "out",
    );
}

#[test]
fn run_too_many_args() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_map ${handle} --trim x",
        "out",
    );
}

#[test]
fn run_not_found() {
    test::run_script_and_error(vec![create("")], "out = array_map bad_handle --trim", "out");
}

fn mapped_values(script: &str) -> Vec<String> {
    let mut context = test::run_script_and_validate(
        vec![create(""), array::create("")],
        script,
        CommandValidation::Contains("out".to_string(), "handle:".to_string()),
    );
    let state = get_handles_sub_state(&mut context.state);
    match state.remove(context.variables.get("out").unwrap()).unwrap() {
        StateValue::List(list) => list
            .iter()
            .map(|value| get_as_string(value).unwrap())
            .collect(),
        _ => panic!("Invalid handle type."),
    }
}

#[test]
fn run_map_uppercase_lowercase() {
    assert_eq!(
        mapped_values("handle = array aBc De\nout = array_map ${handle} --uppercase"),
        vec!["ABC", "DE"]
    );
    assert_eq!(
        mapped_values("handle = array aBc De\nout = array_map ${handle} --lowercase"),
        vec!["abc", "de"]
    );
}

#[test]
fn run_map_trim() {
    assert_eq!(
        mapped_values("handle = array \" a \" \"b  \"\nout = array_map ${handle} --trim"),
        vec!["a", "b"]
    );
}

#[test]
fn run_map_prefix_suffix() {
    assert_eq!(
        mapped_values("handle = array a b\nout = array_map ${handle} --prefix x-"),
        vec!["x-a", "x-b"]
    );
    assert_eq!(
        mapped_values("handle = array a b\nout = array_map ${handle} --suffix .txt"),
        vec!["a.txt", "b.txt"]
    );
}
