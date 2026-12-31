use super::*;
use crate::test;
use crate::test::CommandValidation;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_with_args() {
    test::run_script_and_error(vec![create("")], "out = uuid extra", "out");
}

#[test]
fn run_valid() {
    let context = test::run_script_and_validate(
        vec![create("")],
        "out = uuid",
        CommandValidation::StringLength("out".to_string(), 36),
    );

    let value = context.variables.get("out").unwrap();
    let parts: Vec<&str> = value.split('-').collect();
    assert_eq!(parts.len(), 5);
    assert_eq!(parts[0].len(), 8);
    assert_eq!(parts[1].len(), 4);
    assert_eq!(parts[2].len(), 4);
    assert_eq!(parts[3].len(), 4);
    assert_eq!(parts[4].len(), 12);
    // Version 4 and RFC 4122 variant bits.
    assert!(parts[2].starts_with('4'));
    assert!(matches!(
        parts[3].chars().next(),
        Some('8' | '9' | 'a' | 'b')
    ));
    assert!(value
        .chars()
        .all(|ch| ch == '-' || ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()));
}

#[test]
fn run_aliases() {
    test::run_script_and_validate(
        vec![create("")],
        "out = random_uuid",
        CommandValidation::StringLength("out".to_string(), 36),
    );
    test::run_script_and_validate(
        vec![create("")],
        "out = rand_uuid",
        CommandValidation::StringLength("out".to_string(), 36),
    );
}
