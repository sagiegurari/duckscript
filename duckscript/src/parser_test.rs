use super::*;
use crate::test;

#[test]
fn parse_pre_process_line_empty() {
    let chars: Vec<char> = "".chars().collect();
    let output = parse_pre_process_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(output.is_err());
}

#[test]
fn parse_pre_process_line_all_spaces() {
    let chars: Vec<char> = "    ".chars().collect();
    let output = parse_pre_process_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(output.is_err());
}

#[test]
fn parse_pre_process_line_just_command() {
    let chars: Vec<char> = "test_command".chars().collect();
    let output = parse_pre_process_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(output.is_ok());
    let instruction = test::get_pre_process_instruction(&output.unwrap());
    assert_eq!(instruction.command.unwrap(), "test_command");
    assert!(instruction.arguments.is_none());
}

#[test]
fn parse_pre_process_line_just_command_with_spaces() {
    let chars: Vec<char> = "   test_command   ".chars().collect();
    let output = parse_pre_process_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(output.is_ok());
    let instruction = test::get_pre_process_instruction(&output.unwrap());
    assert_eq!(instruction.command.unwrap(), "test_command");
    assert!(instruction.arguments.is_none());
}

#[test]
fn parse_pre_process_line_just_command_with_arguments() {
    let chars: Vec<char> = r#"   test_command   arg1 arg2 "arg3.1 arg3.2""#.chars().collect();
    let output = parse_pre_process_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(output.is_ok());
    let instruction = test::get_pre_process_instruction(&output.unwrap());
    assert_eq!(instruction.command.unwrap(), "test_command");
    assert_eq!(
        instruction.arguments.unwrap(),
        vec!["arg1", "arg2", "arg3.1 arg3.2"]
    );
}

#[test]
fn parse_next_argument_empty() {
    let chars: Vec<char> = "".chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 0);
    assert!(value.is_none());
}

#[test]
fn parse_next_argument_spaces_only() {
    let chars: Vec<char> = "   ".chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 3);
    assert!(value.is_none());
}

#[test]
fn parse_next_argument_value_only() {
    let chars: Vec<char> = "test".chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 4);
    assert_eq!(value.unwrap(), "test");
}

#[test]
fn parse_next_argument_value_after_spaces() {
    let chars: Vec<char> = "  test".chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 6);
    assert_eq!(value.unwrap(), "test");
}

#[test]
fn parse_next_argument_value_in_middle_of_spaces() {
    let chars: Vec<char> = "  test  ".chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 6);
    assert_eq!(value.unwrap(), "test");
}

#[test]
fn parse_next_argument_value_in_middle_of_spaces_start_in_middle_of_value() {
    let chars: Vec<char> = "  test  ".chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 3, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 6);
    assert_eq!(value.unwrap(), "est");
}

#[test]
fn parse_next_argument_value_with_quots() {
    let chars: Vec<char> = r#"  "test"  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 8);
    assert_eq!(value.unwrap(), "test");
}

#[test]
fn parse_next_argument_empty_with_quots() {
    let chars: Vec<char> = r#"  ""  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 4);
    assert_eq!(value.unwrap(), "");
}

#[test]
fn parse_next_argument_value_with_control() {
    let chars: Vec<char> = r#"  \"test\"\\\n\r\t test   "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 18);
    assert_eq!(value.unwrap(), "\"test\"\\\n\r\t");
}

#[test]
fn parse_next_argument_value_with_space_in_middle() {
    let chars: Vec<char> = r#"  "test \"test\""  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 17);
    assert_eq!(value.unwrap(), "test \"test\"");
}

#[test]
fn parse_next_argument_value_with_comment_in_middle() {
    let chars: Vec<char> = r#"  "test \"test\" #test test"  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 28);
    assert_eq!(value.unwrap(), "test \"test\" #test test");
}

#[test]
fn parse_next_argument_value_with_comment_afterwards() {
    let chars: Vec<char> = r#"  test#comment"#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 14);
    assert_eq!(value.unwrap(), "test");
}

#[test]
fn parse_next_argument_value_with_comment_afterwards_wrapped_with_quotes() {
    let chars: Vec<char> = r#"  "test#comment""#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 16);
    assert_eq!(value.unwrap(), "test#comment");
}

#[test]
fn parse_next_argument_value_with_control_error() {
    let chars: Vec<char> = r#"  \a  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_err());
}

#[test]
fn parse_next_argument_value_with_partial_variable_control_error() {
    let chars: Vec<char> = r#"  \$  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_err());
}

#[test]
fn parse_next_argument_value_with_control_end_error() {
    let chars: Vec<char> = r#"  \"#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_err());
}

#[test]
fn parse_next_argument_value_with_variable_control() {
    let chars: Vec<char> = r#"  \${out}  "#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 9);
    assert_eq!(value.unwrap(), "\\${out}");
}

#[test]
fn parse_next_argument_value_with_quote_end_error() {
    let chars: Vec<char> = r#"  ""#.chars().collect();
    let result = parse_next_argument(&InstructionMetaInfo::new(), &chars, 0, false);

    assert!(result.is_err());
}

#[test]
fn parse_arguments_empty() {
    let chars: Vec<char> = "".chars().collect();
    let result = parse_arguments(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let arguments = result.unwrap();

    assert!(arguments.is_none());
}

#[test]
fn parse_arguments_only_spaces() {
    let chars: Vec<char> = "        ".chars().collect();
    let result = parse_arguments(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let arguments = result.unwrap();

    assert!(arguments.is_none());
}

#[test]
fn parse_arguments_only_value() {
    let chars: Vec<char> = "test".chars().collect();
    let result = parse_arguments(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let arguments = result.unwrap();

    assert_eq!(arguments.unwrap(), vec!["test"]);
}

#[test]
fn parse_arguments_value_in_middle_of_spaces() {
    let chars: Vec<char> = "  test  ".chars().collect();
    let result = parse_arguments(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let arguments = result.unwrap();

    assert_eq!(arguments.unwrap(), vec!["test"]);
}

#[test]
fn parse_arguments_value_with_equals() {
    let chars: Vec<char> = "  a=b  ".chars().collect();
    let result = parse_arguments(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let arguments = result.unwrap();

    assert_eq!(arguments.unwrap(), vec!["a=b"]);
}

#[test]
fn parse_arguments_multiple_values() {
    let chars: Vec<char> = r#"  test  "test \"test\"" ${value} %{value}"#.chars().collect();
    let result = parse_arguments(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let arguments = result.unwrap();

    assert_eq!(
        arguments.unwrap(),
        vec!["test", "test \"test\"", "${value}", "%{value}"]
    );
}

#[test]
fn find_label_empty() {
    let chars: Vec<char> = "".chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(value.is_none());
}

#[test]
fn find_label_only_spaces() {
    let chars: Vec<char> = "        ".chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(value.is_none());
}

#[test]
fn find_label_none_label_between_spaces() {
    let chars: Vec<char> = "   label     ".chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 3);
    assert!(value.is_none());
}

#[test]
fn find_label_label_between_spaces() {
    let chars: Vec<char> = "   :label     ".chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, 9);
    assert_eq!(value.unwrap(), ":label");
}

#[test]
fn find_label_label_with_comment_afterwards() {
    let chars: Vec<char> = "   :label#comment".chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, chars.len());
    assert_eq!(value.unwrap(), ":label");
}

#[test]
fn find_label_label_with_quote_error() {
    let chars: Vec<char> = r#"   :"label"     "#.chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_err());
}

#[test]
fn find_label_label_with_control_error() {
    let chars: Vec<char> = r#"   :\\label     "#.chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, 0);

    assert!(result.is_err());
}

#[test]
fn find_label_post_value_index() {
    let chars: Vec<char> = r#"   :label     "#.chars().collect();
    let result = find_label(&InstructionMetaInfo::new(), &chars, chars.len() - 2);

    assert!(result.is_ok());

    let (index, value) = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(value.is_none());
}

#[test]
fn find_output_and_command_empty() {
    let chars: Vec<char> = "".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(instruction.output.is_none());
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_only_spaces() {
    let chars: Vec<char> = "        ".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(instruction.output.is_none());
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_single_value_between_spaces() {
    let chars: Vec<char> = "   command     ".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, 10);
    assert!(instruction.output.is_none());
    assert_eq!(instruction.command.unwrap(), "command");
}

#[test]
fn find_output_and_command_single_value_only() {
    let chars: Vec<char> = "command".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(instruction.output.is_none());
    assert_eq!(instruction.command.unwrap(), "command");
}

#[test]
fn find_output_and_command_single_value_with_comment_afterwards() {
    let chars: Vec<char> = "   command#comment".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(instruction.output.is_none());
    assert_eq!(instruction.command.unwrap(), "command");
}

#[test]
fn find_output_and_command_single_value_with_quote_error() {
    let chars: Vec<char> = r#"   "command"     "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_err());
}

#[test]
fn find_output_and_command_single_value_with_control_error() {
    let chars: Vec<char> = r#"   c\\ommand     "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_err());
}

#[test]
fn find_output_and_command_post_value_index() {
    let chars: Vec<char> = r#"   command     "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(
        &InstructionMetaInfo::new(),
        &chars,
        chars.len() - 2,
        &mut instruction,
    );

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(instruction.output.is_none());
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_single_value_with_equals_between_spaces() {
    let chars: Vec<char> = "   variable  =   ".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, 14);
    assert_eq!(instruction.output.unwrap(), "variable");
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_single_value_with_equals_only() {
    let chars: Vec<char> = "variable=".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert_eq!(instruction.output.unwrap(), "variable");
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_single_value_with_equals2_between_spaces() {
    let chars: Vec<char> = "   variable=   ".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, 12);
    assert_eq!(instruction.output.unwrap(), "variable");
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_single_value_with_equals_with_comment_afterwards() {
    let chars: Vec<char> = "   variable=#comment".chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, 12);
    assert_eq!(instruction.output.unwrap(), "variable");
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_single_value_with_equals_with_quote_error() {
    let chars: Vec<char> = r#"   "variable"  =   "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_err());
}

#[test]
fn find_output_and_command_single_value_with_equals_with_control_error() {
    let chars: Vec<char> = r#"   v\\ariable  =   "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_err());
}

#[test]
fn find_output_and_command_post_value_index_with_equals() {
    let chars: Vec<char> = r#"   variable =    "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(
        &InstructionMetaInfo::new(),
        &chars,
        chars.len() - 2,
        &mut instruction,
    );

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert!(instruction.output.is_none());
    assert!(instruction.command.is_none());
}

#[test]
fn find_output_and_command_output_command_only() {
    let chars: Vec<char> = r#"variable=command"#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, chars.len());
    assert_eq!(instruction.output.unwrap(), "variable");
    assert_eq!(instruction.command.unwrap(), "command");
}

#[test]
fn find_output_and_command_output_command_with_spaces() {
    let chars: Vec<char> = r#"    variable   =   command   "#.chars().collect();
    let mut instruction = ScriptInstruction::new();
    let result = find_output_and_command(&InstructionMetaInfo::new(), &chars, 0, &mut instruction);

    assert!(result.is_ok());

    let index = result.unwrap();

    assert_eq!(index, 26);
    assert_eq!(instruction.output.unwrap(), "variable");
    assert_eq!(instruction.command.unwrap(), "command");
}

#[test]
fn parse_command_line_empty() {
    let chars: Vec<char> = r#""#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    test::assert_empty_instruction(&instruction);
}

#[test]
fn parse_command_line_all_spaces() {
    let chars: Vec<char> = r#"     "#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    test::assert_empty_instruction(&instruction);
}

#[test]
fn parse_command_line_comment() {
    let chars: Vec<char> = r#"  #test   "#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    test::assert_empty_instruction(&instruction);
}

#[test]
fn parse_command_line_only_label() {
    let chars: Vec<char> = r#":label"#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    let instruction_type = test::get_script_instruction(&instruction);

    assert_eq!(instruction_type.label.unwrap(), ":label");
    assert!(instruction_type.output.is_none());
    assert!(instruction_type.command.is_none());
    assert!(instruction_type.arguments.is_none());
}

#[test]
fn parse_command_line_only_output_variable() {
    let chars: Vec<char> = r#"variable="#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    let instruction_type = test::get_script_instruction(&instruction);

    assert!(instruction_type.label.is_none());
    assert_eq!(instruction_type.output.unwrap(), "variable");
    assert!(instruction_type.command.is_none());
    assert!(instruction_type.arguments.is_none());
}

#[test]
fn parse_command_line_only_command() {
    let chars: Vec<char> = r#"command"#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    let instruction_type = test::get_script_instruction(&instruction);

    assert!(instruction_type.label.is_none());
    assert!(instruction_type.output.is_none());
    assert_eq!(instruction_type.command.unwrap(), "command");
    assert!(instruction_type.arguments.is_none());
}

#[test]
fn parse_command_line_all_no_spaces() {
    let chars: Vec<char> = r#":label variable=command arg1 arg2 arg3"#.chars().collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    let instruction_type = test::get_script_instruction(&instruction);

    assert_eq!(instruction_type.label.unwrap(), ":label");
    assert_eq!(instruction_type.output.unwrap(), "variable");
    assert_eq!(instruction_type.command.unwrap(), "command");
    assert_eq!(
        instruction_type.arguments.unwrap(),
        vec!["arg1", "arg2", "arg3"]
    );
}

#[test]
fn parse_command_line_all_with_spaces() {
    let chars: Vec<char> = r#"   :label   variable   =  command    arg1   arg2 arg3   "#
        .chars()
        .collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    let instruction_type = test::get_script_instruction(&instruction);

    assert_eq!(instruction_type.label.unwrap(), ":label");
    assert_eq!(instruction_type.output.unwrap(), "variable");
    assert_eq!(instruction_type.command.unwrap(), "command");
    assert_eq!(
        instruction_type.arguments.unwrap(),
        vec!["arg1", "arg2", "arg3"]
    );
}

#[test]
fn parse_command_line_all_complex() {
    let chars: Vec<char> =
        r#":label_test variable_test = command_test arg1 arg2 "  arg3 arg3 arg3  " #some comment"#
            .chars()
            .collect();
    let result = parse_command_line(&chars, InstructionMetaInfo::new(), 0);

    assert!(result.is_ok());

    let instruction = result.unwrap();
    let instruction_type = test::get_script_instruction(&instruction);

    assert_eq!(instruction_type.label.unwrap(), ":label_test");
    assert_eq!(instruction_type.output.unwrap(), "variable_test");
    assert_eq!(instruction_type.command.unwrap(), "command_test");
    assert_eq!(
        instruction_type.arguments.unwrap(),
        vec!["arg1", "arg2", "  arg3 arg3 arg3  "]
    );
}

#[test]
fn parse_lines_all() {
    let text = r#"
!print test pre process line

:label_test variable_test = command_test arg1 arg2 "  arg3 arg3 arg3  " \\\\ #some comment

#comment
!print test
"#;
    let result = parse_lines(text, InstructionMetaInfo::new());

    assert!(result.is_ok());

    let instructions = result.unwrap();

    assert_eq!(instructions.len(), 7);

    for (line_number, instruction) in (1..).zip(instructions.iter()) {
        assert_eq!(line_number, instruction.meta_info.line.unwrap());
    }

    test::assert_empty_instruction(&instructions[0]);
    test::assert_empty_instruction(&instructions[2]);
    test::assert_empty_instruction(&instructions[4]);
    test::assert_empty_instruction(&instructions[5]);

    let mut pre_process_instruction = test::get_pre_process_instruction(&instructions[1]);
    assert_eq!(pre_process_instruction.command.unwrap(), "print");
    assert_eq!(
        pre_process_instruction.arguments.unwrap(),
        vec!["test", "pre", "process", "line"]
    );
    pre_process_instruction = test::get_pre_process_instruction(&instructions[6]);
    assert_eq!(pre_process_instruction.command.unwrap(), "print");
    assert_eq!(pre_process_instruction.arguments.unwrap(), vec!["test"]);

    let script_instruction = test::get_script_instruction(&instructions[3]);
    assert_eq!(script_instruction.label.unwrap(), ":label_test");
    assert_eq!(script_instruction.output.unwrap(), "variable_test");
    assert_eq!(script_instruction.command.unwrap(), "command_test");
    assert_eq!(
        script_instruction.arguments.unwrap(),
        vec!["arg1", "arg2", "  arg3 arg3 arg3  ", "\\\\"]
    );
}

#[test]
fn parse_file_not_found() {
    let result = parse_file("./src/test/scripts/not_found.ds");

    assert!(result.is_err());
}

#[test]
fn parse_file_simple() {
    let result = parse_file("./src/test/scripts/simple.ds");

    assert!(result.is_ok());

    let instructions = result.unwrap();

    assert_eq!(instructions.len(), 7);

    for (line_number, instruction) in (1..).zip(instructions.iter()) {
        assert_eq!(line_number, instruction.meta_info.line.unwrap());
    }

    test::assert_empty_instruction(&instructions[0]);
    test::assert_empty_instruction(&instructions[2]);
    test::assert_empty_instruction(&instructions[4]);
    test::assert_empty_instruction(&instructions[5]);

    let mut pre_process_instruction = test::get_pre_process_instruction(&instructions[1]);
    assert_eq!(pre_process_instruction.command.unwrap(), "print");
    assert_eq!(
        pre_process_instruction.arguments.unwrap(),
        vec!["test", "pre", "process", "line"]
    );
    pre_process_instruction = test::get_pre_process_instruction(&instructions[6]);
    assert_eq!(pre_process_instruction.command.unwrap(), "print");
    assert_eq!(pre_process_instruction.arguments.unwrap(), vec!["test"]);

    let script_instruction = test::get_script_instruction(&instructions[3]);
    assert_eq!(script_instruction.label.unwrap(), ":label_test");
    assert_eq!(script_instruction.output.unwrap(), "variable_test");
    assert_eq!(script_instruction.command.unwrap(), "command_test");
    assert_eq!(
        script_instruction.arguments.unwrap(),
        vec!["arg1", "arg2", "  arg3 arg3 arg3  "]
    );
}

#[test]
fn parse_file_single_extend() {
    let result = parse_file("./src/test/scripts/include_file.ds");

    assert!(result.is_ok());

    let instructions = result.unwrap();

    assert_eq!(instructions.len(), 8);

    let mut line_number = 1;
    let mut skip_line = true;
    for instruction in &instructions {
        assert_eq!(line_number, instruction.meta_info.line.unwrap());
        if skip_line {
            skip_line = false;
        } else {
            line_number += 1;
        }
    }

    test::assert_empty_instruction(&instructions[1]);
    test::assert_empty_instruction(&instructions[3]);
    test::assert_empty_instruction(&instructions[6]);
    test::assert_empty_instruction(&instructions[5]);

    let mut pre_process_instruction = test::get_pre_process_instruction(&instructions[0]);
    assert_eq!(pre_process_instruction.command.unwrap(), "include_files");
    assert_eq!(
        pre_process_instruction.arguments.unwrap(),
        vec!["./simple.ds"]
    );
    pre_process_instruction = test::get_pre_process_instruction(&instructions[2]);
    assert_eq!(pre_process_instruction.command.unwrap(), "print");
    assert_eq!(
        pre_process_instruction.arguments.unwrap(),
        vec!["test", "pre", "process", "line"]
    );
    pre_process_instruction = test::get_pre_process_instruction(&instructions[7]);
    assert_eq!(pre_process_instruction.command.unwrap(), "print");
    assert_eq!(pre_process_instruction.arguments.unwrap(), vec!["test"]);

    let script_instruction = test::get_script_instruction(&instructions[4]);
    assert_eq!(script_instruction.label.unwrap(), ":label_test");
    assert_eq!(script_instruction.output.unwrap(), "variable_test");
    assert_eq!(script_instruction.command.unwrap(), "command_test");
    assert_eq!(
        script_instruction.arguments.unwrap(),
        vec!["arg1", "arg2", "  arg3 arg3 arg3  "]
    );
}
