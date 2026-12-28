use duckscript::types::instruction::{Instruction, InstructionType};
use std::cmp::min;

#[cfg(test)]
#[path = "./instruction_query_test.rs"]
mod instruction_query_test;

#[derive(Debug, Clone)]
pub(crate) struct Positions {
    pub(crate) middle: Vec<usize>,
    pub(crate) end: usize,
}

fn get_start(start: Option<usize>) -> usize {
    start.unwrap_or_default()
}

fn get_end(end: Option<usize>, instructions: &[Instruction]) -> usize {
    match end {
        Some(value) => min(instructions.len(), value),
        None => instructions.len(),
    }
}

// Callers are spread across the flow-control commands (forin/function/ifelse/while)
// plus tests; grouping these search parameters into a struct would churn all of them
// for no behaviour change, so keep the flat signature.
#[allow(clippy::too_many_arguments)]
pub(crate) fn find_commands(
    instructions: &Vec<Instruction>,
    start_names: &Vec<String>,
    middle_names: &Vec<String>,
    end_names: &Vec<String>,
    start: Option<usize>,
    end: Option<usize>,
    allow_recursive: bool,
    start_blocks: &Vec<String>,
    end_blocks: &Vec<String>,
) -> Result<Option<Positions>, String> {
    if start_names.is_empty() || end_names.is_empty() {
        Err("No command names/aliases provided for search.".to_string())
    } else {
        let start_index = get_start(start);
        let end_index = get_end(end, instructions);

        let mut positions = Positions {
            middle: vec![],
            end: 0,
        };
        let mut skip_to = start_index;
        let mut block_delta = 0;
        for line in start_index..end_index {
            if line >= skip_to {
                let instruction = &instructions[line];

                if let InstructionType::Script(ref script_instruction) =
                    instruction.instruction_type
                {
                    if let Some(ref command) = script_instruction.command {
                        if start_blocks.contains(command) {
                            block_delta += 1;
                        } else if middle_names.contains(command) {
                            positions.middle.push(line);
                        } else if end_blocks.contains(command) && block_delta > 0 {
                            block_delta -= 1;
                        } else if end_names.contains(command) {
                            positions.end = line;
                            return Ok(Some(positions));
                        } else if start_names.contains(command) {
                            if allow_recursive {
                                {
                                    let positions_options = find_commands(
                                        instructions,
                                        start_names,
                                        middle_names,
                                        end_names,
                                        Some(line + 1),
                                        Some(end_index),
                                        allow_recursive,
                                        start_blocks,
                                        end_blocks,
                                    )?;
                                    match positions_options {
                                    Some(sub_positions) => {
                                        skip_to = sub_positions.end + 1;

                                    }
                                    None => return Err(format!("Unsupported nested structure: {} found but end of structure not found.",command).to_string()),
                                }
                                };
                            } else {
                                return Err(format!(
                                    "Unsupported nested structure: {} found.",
                                    command
                                )
                                .to_string());
                            }
                        }
                    }
                }
            }
        }

        Err(format!(
            "Missing end of structure for start names: {:?} start: {} end: {}",
            start_names, start_index, end_index
        )
        .to_string())
    }
}
