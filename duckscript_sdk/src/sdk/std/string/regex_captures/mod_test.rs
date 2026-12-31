use super::*;
use crate::test;
use crate::test::CommandValidation;
use crate::utils::state::get_handles_sub_state;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

fn run_and_get_list(script: &str) -> Vec<String> {
    let mut context =
        test::run_script_and_validate(vec![create("")], script, CommandValidation::Ignore);

    let state = get_handles_sub_state(&mut context.state);
    let list_value = state.remove(context.variables.get("out").unwrap()).unwrap();
    match list_value {
        StateValue::List(list) => list
            .into_iter()
            .map(|value| match value {
                StateValue::String(text) => text,
                _ => panic!("Invalid handle value."),
            })
            .collect(),
        _ => panic!("Invalid type."),
    }
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = regex_captures", "out");
}

#[test]
fn run_single_argument() {
    test::run_script_and_error(vec![create("")], "out = regex_captures abc", "out");
}

#[test]
fn run_captures() {
    let list = run_and_get_list(r#"out = regex_captures "2026-12-31" "(\\d+)-(\\d+)-(\\d+)""#);

    assert_eq!(list, vec!["2026-12-31", "2026", "12", "31"]);
}

#[test]
fn run_no_groups() {
    let list = run_and_get_list(r#"out = regex_captures abc123 "\\d+""#);

    assert_eq!(list, vec!["123"]);
}

#[test]
fn run_optional_group_not_matched() {
    let list = run_and_get_list(r#"out = regex_captures abc "([a-z]+)(\\d+)?""#);

    assert_eq!(list, vec!["abc", "abc", ""]);
}

#[test]
fn run_no_match() {
    let list = run_and_get_list(r#"out = regex_captures abc "\\d+""#);

    assert_eq!(list.len(), 0);
}

#[test]
fn run_invalid_pattern() {
    test::run_script_and_error(vec![create("")], r#"out = regex_captures abc "(""#, "out");
}
