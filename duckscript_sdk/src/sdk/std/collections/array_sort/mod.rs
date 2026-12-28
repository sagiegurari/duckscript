use crate::utils::pckg;
use crate::utils::state::{get_handles_sub_state, mutate_list};
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;
use std::cmp::Ordering;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

fn value_to_string(value: &StateValue) -> String {
    match value {
        StateValue::String(text) => text.clone(),
        StateValue::Boolean(flag) => flag.to_string(),
        StateValue::Number(number) => number.to_string(),
        StateValue::UnsignedNumber(number) => number.to_string(),
        StateValue::Number32Bit(number) => number.to_string(),
        StateValue::UnsignedNumber32Bit(number) => number.to_string(),
        StateValue::Number64Bit(number) => number.to_string(),
        StateValue::UnsignedNumber64Bit(number) => number.to_string(),
        _ => String::new(),
    }
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "ArraySort")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["array_sort".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        let mut numeric = false;
        let mut desc = false;
        let mut handle: Option<String> = None;

        for argument in &context.arguments {
            match argument.as_str() {
                "--numeric" => numeric = true,
                "--desc" => desc = true,
                _ => {
                    if handle.is_some() {
                        return CommandResult::Error("Too many arguments provided.".to_string());
                    }
                    handle = Some(argument.clone());
                }
            }
        }

        match handle {
            None => CommandResult::Error("Array handle not provided.".to_string()),
            Some(key) => {
                let state = get_handles_sub_state(context.state);
                let result = mutate_list(key, state, |list| {
                    list.sort_by(|left, right| {
                        let left_text = value_to_string(left);
                        let right_text = value_to_string(right);
                        let ordering = if numeric {
                            match (left_text.parse::<f64>(), right_text.parse::<f64>()) {
                                (Ok(left_number), Ok(right_number)) => left_number
                                    .partial_cmp(&right_number)
                                    .unwrap_or(Ordering::Equal),
                                _ => left_text.cmp(&right_text),
                            }
                        } else {
                            left_text.cmp(&right_text)
                        };

                        if desc {
                            ordering.reverse()
                        } else {
                            ordering
                        }
                    });
                    Ok(None)
                });

                match result {
                    Ok(_) => CommandResult::Continue(Some("true".to_string())),
                    Err(error) => CommandResult::Error(error),
                }
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
