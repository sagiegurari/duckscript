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
    test::run_script_and_error(vec![create("")], "out = split_limit", "out");
}

#[test]
fn run_single_arg() {
    test::run_script_and_error(vec![create("")], "out = split_limit abc", "out");
}

#[test]
fn run_two_args() {
    test::run_script_and_error(vec![create("")], r#"out = split_limit "a,b" ",""#, "out");
}

#[test]
fn run_split_limit() {
    let list = run_and_get_list(r#"out = split_limit "a,b,c,d" "," 2"#);

    assert_eq!(list, vec!["a", "b,c,d"]);
}

#[test]
fn run_split_limit_one() {
    let list = run_and_get_list(r#"out = split_limit "a,b,c" "," 1"#);

    assert_eq!(list, vec!["a,b,c"]);
}

#[test]
fn run_split_limit_bigger_than_parts() {
    let list = run_and_get_list(r#"out = split_limit "a,b,c" "," 10"#);

    assert_eq!(list, vec!["a", "b", "c"]);
}

#[test]
fn run_split_delimiter_not_found() {
    let list = run_and_get_list(r#"out = split_limit abc "," 2"#);

    assert_eq!(list, vec!["abc"]);
}

#[test]
fn run_split_empty_parts() {
    let list = run_and_get_list(r#"out = split_limit ",a,,b," "," 3"#);

    assert_eq!(list, vec!["", "a", ",b,"]);
}

#[test]
fn run_limit_zero() {
    test::run_script_and_error(vec![create("")], r#"out = split_limit "a,b" "," 0"#, "out");
}

#[test]
fn run_limit_negative() {
    test::run_script_and_error(vec![create("")], r#"out = split_limit "a,b" "," -1"#, "out");
}

#[test]
fn run_limit_non_numeric() {
    test::run_script_and_error(
        vec![create("")],
        r#"out = split_limit "a,b" "," xyz"#,
        "out",
    );
}

#[test]
fn run_empty_delimiter() {
    test::run_script_and_error(vec![create("")], r#"out = split_limit abc "" 2"#, "out");
}
