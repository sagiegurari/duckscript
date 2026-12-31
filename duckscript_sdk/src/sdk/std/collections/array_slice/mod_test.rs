use super::*;
use crate::sdk::std::collections::array;
use crate::test;
use crate::test::CommandValidation;
use crate::utils::state::{get_as_string, get_handles_sub_state};

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = array_slice", "out");
}

#[test]
fn run_only_handle() {
    test::run_script_and_error(vec![create("")], "out = array_slice handle", "out");
}

#[test]
fn run_too_many_args() {
    test::run_script_and_error(vec![create("")], "out = array_slice handle 0 1 2", "out");
}

#[test]
fn run_non_numeric() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_slice ${handle} x",
        "out",
    );
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_slice ${handle} 0 x",
        "out",
    );
}

#[test]
fn run_not_found() {
    test::run_script_and_error(vec![create("")], "out = array_slice bad_handle 0", "out");
}

fn sliced_values(script: &str) -> Vec<String> {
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
fn run_slice_start_end() {
    assert_eq!(
        sliced_values("handle = array a b c d\nout = array_slice ${handle} 1 3"),
        vec!["b", "c"]
    );
}

#[test]
fn run_slice_to_end() {
    assert_eq!(
        sliced_values("handle = array a b c d\nout = array_slice ${handle} 2"),
        vec!["c", "d"]
    );
}

#[test]
fn run_slice_negative() {
    assert_eq!(
        sliced_values("handle = array a b c d\nout = array_slice ${handle} -3 -1"),
        vec!["b", "c"]
    );
    assert_eq!(
        sliced_values("handle = array a b c d\nout = array_slice ${handle} -2"),
        vec!["c", "d"]
    );
}

#[test]
fn run_slice_clamped() {
    assert_eq!(
        sliced_values("handle = array a b c\nout = array_slice ${handle} -100 100"),
        vec!["a", "b", "c"]
    );
    assert_eq!(
        sliced_values("handle = array a b c\nout = array_slice ${handle} 10 20"),
        Vec::<String>::new()
    );
    assert_eq!(
        sliced_values("handle = array a b c\nout = array_slice ${handle} 2 1"),
        Vec::<String>::new()
    );
}
