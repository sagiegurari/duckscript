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
    test::run_script_and_error(vec![create("")], "out = array_sort", "out");
}

fn sorted_values(script: &str) -> Vec<String> {
    let mut context = test::run_script_and_validate(
        vec![create(""), array::create("")],
        script,
        CommandValidation::Contains("handle".to_string(), "handle:".to_string()),
    );
    let state = get_handles_sub_state(&mut context.state);
    match state
        .remove(context.variables.get("handle").unwrap())
        .unwrap()
    {
        StateValue::List(list) => list.iter().map(value_to_string).collect(),
        _ => panic!("Invalid handle type."),
    }
}

#[test]
fn run_sort_text() {
    assert_eq!(
        sorted_values("handle = array banana apple cherry\narray_sort ${handle}"),
        vec!["apple", "banana", "cherry"]
    );
}

#[test]
fn run_sort_numeric_desc() {
    assert_eq!(
        sorted_values("handle = array 3 1 10 2\narray_sort --numeric --desc ${handle}"),
        vec!["10", "3", "2", "1"]
    );
}
