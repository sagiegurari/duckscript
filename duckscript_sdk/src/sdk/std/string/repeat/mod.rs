use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

const MAX_COUNT: usize = 100_000;
const MAX_LENGTH: usize = 1_000_000;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "Repeat")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["repeat".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            CommandResult::Error("Two arguments are required.".to_string())
        } else {
            let text = &context.arguments[0];

            let count = match context.arguments[1].parse::<usize>() {
                Ok(value) => value,
                Err(_) => {
                    return CommandResult::Error(format!(
                        "Non numeric count value: {} provided.",
                        context.arguments[1]
                    ))
                }
            };

            if count > MAX_COUNT {
                return CommandResult::Error(format!(
                    "Count value cannot be bigger than {}.",
                    MAX_COUNT
                ));
            }

            match text.len().checked_mul(count) {
                Some(total_length) if total_length <= MAX_LENGTH => {
                    CommandResult::Continue(Some(text.repeat(count)))
                }
                _ => CommandResult::Error(format!(
                    "Repeated text length cannot be bigger than {}.",
                    MAX_LENGTH
                )),
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
