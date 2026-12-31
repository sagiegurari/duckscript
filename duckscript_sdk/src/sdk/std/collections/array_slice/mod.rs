use crate::utils::pckg;
use crate::utils::state::{get_handles_sub_state, put_handle};
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

fn normalize_index(index: i64, length: usize) -> usize {
    let length = length as i64;
    let resolved = if index < 0 { length + index } else { index };
    resolved.clamp(0, length) as usize
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "ArraySlice")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["array_slice".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            return CommandResult::Error("Array handle or start index not provided.".to_string());
        }
        if context.arguments.len() > 3 {
            return CommandResult::Error("Too many arguments provided.".to_string());
        }

        let start: i64 = match context.arguments[1].parse() {
            Ok(value) => value,
            Err(_) => {
                return CommandResult::Error(format!(
                    "Non numeric start index: {} provided.",
                    context.arguments[1]
                ));
            }
        };
        let end: Option<i64> = if context.arguments.len() == 3 {
            match context.arguments[2].parse() {
                Ok(value) => Some(value),
                Err(_) => {
                    return CommandResult::Error(format!(
                        "Non numeric end index: {} provided.",
                        context.arguments[2]
                    ));
                }
            }
        } else {
            None
        };

        let list = {
            let state = get_handles_sub_state(context.state);
            match state.get(&context.arguments[0]) {
                Some(StateValue::List(list)) => list.clone(),
                Some(_) => {
                    return CommandResult::Error("Invalid handle provided.".to_string());
                }
                None => {
                    return CommandResult::Error(format!(
                        "Array for handle: {} not found.",
                        context.arguments[0]
                    ));
                }
            }
        };

        let start = normalize_index(start, list.len());
        let end = match end {
            Some(end) => normalize_index(end, list.len()),
            None => list.len(),
        };
        let sliced = if start >= end {
            vec![]
        } else {
            list[start..end].to_vec()
        };

        let key = put_handle(context.state, StateValue::List(sliced));
        CommandResult::Continue(Some(key))
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
