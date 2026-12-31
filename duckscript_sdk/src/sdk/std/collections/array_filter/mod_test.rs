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
    test::run_script_and_error(vec![create("")], "out = array_filter", "out");
}

#[test]
fn run_only_handle() {
    test::run_script_and_error(vec![create("")], "out = array_filter handle", "out");
}

#[test]
fn run_missing_value() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_filter ${handle} --contains",
        "out",
    );
}

#[test]
fn run_unknown_predicate() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_filter ${handle} --bogus x",
        "out",
    );
}

#[test]
fn run_too_many_args() {
    test::run_script_and_error(
        vec![create(""), array::create("")],
        "handle = array a b\nout = array_filter ${handle} --empty x",
        "out",
    );
}

#[test]
fn run_not_found() {
    test::run_script_and_error(
        vec![create("")],
        "out = array_filter bad_handle --not_empty",
        "out",
    );
}

fn filtered_values(script: &str) -> Vec<String> {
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
fn run_filter_contains() {
    assert_eq!(
        filtered_values(
            "handle = array apple banana apricot\nout = array_filter ${handle} --contains ap"
        ),
        vec!["apple", "apricot"]
    );
}

#[test]
fn run_filter_equals() {
    assert_eq!(
        filtered_values("handle = array a b a\nout = array_filter ${handle} --equals a"),
        vec!["a", "a"]
    );
}

#[test]
fn run_filter_starts_with() {
    assert_eq!(
        filtered_values(
            "handle = array apple banana apricot\nout = array_filter ${handle} --starts_with ap"
        ),
        vec!["apple", "apricot"]
    );
}

#[test]
fn run_filter_ends_with() {
    assert_eq!(
        filtered_values(
            "handle = array apple banana apricot\nout = array_filter ${handle} --ends_with e"
        ),
        vec!["apple"]
    );
}

#[test]
fn run_filter_empty_not_empty() {
    assert_eq!(
        filtered_values("handle = array a \"\" b \"\"\nout = array_filter ${handle} --not_empty"),
        vec!["a", "b"]
    );
    assert_eq!(
        filtered_values("handle = array a \"\" b \"\"\nout = array_filter ${handle} --empty"),
        vec!["", ""]
    );
}
