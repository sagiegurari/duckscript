use super::*;
use crate::sdk::std::collections::{map, map_get, map_put};
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_args() {
    test::run_script_and_error(vec![create("")], "out = map_merge", "out");
}

#[test]
fn run_only_target() {
    test::run_script_and_error(vec![create("")], "out = map_merge handle", "out");
}

#[test]
fn run_target_not_found() {
    test::run_script_and_error(
        vec![create(""), map::create("")],
        "source = map\nout = map_merge bad_handle ${source}",
        "out",
    );
}

#[test]
fn run_source_not_found() {
    test::run_script_and_error(
        vec![create(""), map::create("")],
        "target = map\nout = map_merge ${target} bad_handle",
        "out",
    );
}

#[test]
fn run_merge_later_wins() {
    test::run_script_and_validate(
        vec![
            create(""),
            map::create(""),
            map_put::create(""),
            map_get::create(""),
        ],
        r#"
        target = map
        map_put ${target} a 1
        map_put ${target} b 1
        source1 = map
        map_put ${source1} b 2
        map_put ${source1} c 2
        source2 = map
        map_put ${source2} c 3
        result = map_merge ${target} ${source1} ${source2}
        out = map_get ${target} c
        "#,
        CommandValidation::Match("out".to_string(), "3".to_string()),
    );
    test::run_script_and_validate(
        vec![
            create(""),
            map::create(""),
            map_put::create(""),
            map_get::create(""),
        ],
        r#"
        target = map
        map_put ${target} a 1
        source = map
        map_put ${source} a 2
        result = map_merge ${target} ${source}
        out = map_get ${target} a
        "#,
        CommandValidation::Match("out".to_string(), "2".to_string()),
    );
}

#[test]
fn run_merge_returns_true() {
    test::run_script_and_validate(
        vec![create(""), map::create("")],
        "target = map\nsource = map\nout = map_merge ${target} ${source}",
        CommandValidation::Match("out".to_string(), "true".to_string()),
    );
}

#[test]
fn run_merge_into_itself() {
    test::run_script_and_validate(
        vec![
            create(""),
            map::create(""),
            map_put::create(""),
            map_get::create(""),
        ],
        r#"
        target = map
        map_put ${target} a 1
        map_merge ${target} ${target}
        out = map_get ${target} a
        "#,
        CommandValidation::Match("out".to_string(), "1".to_string()),
    );
}
