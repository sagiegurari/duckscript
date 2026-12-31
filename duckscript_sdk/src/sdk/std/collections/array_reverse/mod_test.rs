use super::*;
use crate::sdk::std::collections::array;
use crate::test;
use crate::test::CommandValidation;
use crate::utils::state::{get_as_string, get_handles_sub_state};
use duckscript::types::runtime::StateValue;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = array_reverse", "out");
}

#[test]
fn run_too_many_args() {
    test::run_script_and_error(vec![create("")], "out = array_reverse a b", "out");
}

#[test]
fn run_not_found() {
    test::run_script_and_error(vec![create("")], "out = array_reverse bad_handle", "out");
}

#[test]
fn run_reverse() {
    let mut context = test::run_script_and_validate(
        vec![create(""), array::create("")],
        "handle = array a b c\nout = array_reverse ${handle}",
        CommandValidation::Match("out".to_string(), "true".to_string()),
    );
    let state = get_handles_sub_state(&mut context.state);
    match state
        .remove(context.variables.get("handle").unwrap())
        .unwrap()
    {
        StateValue::List(list) => {
            let values: Vec<String> = list
                .iter()
                .map(|value| get_as_string(value).unwrap())
                .collect();
            assert_eq!(values, vec!["c", "b", "a"]);
        }
        _ => panic!("Invalid handle type."),
    }
}

#[test]
fn run_reverse_empty() {
    test::run_script_and_validate(
        vec![create(""), array::create("")],
        "handle = array\nout = array_reverse ${handle}",
        CommandValidation::Match("out".to_string(), "true".to_string()),
    );
}
