use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

const MAX_LENGTH: usize = 1_000_000;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "PadStart")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["pad_start".to_string()]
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

            let length = match context.arguments[1].parse::<usize>() {
                Ok(value) => value,
                Err(_) => {
                    return CommandResult::Error(format!(
                        "Non numeric length value: {} provided.",
                        context.arguments[1]
                    ))
                }
            };

            if length > MAX_LENGTH {
                return CommandResult::Error(format!(
                    "Length value cannot be bigger than {}.",
                    MAX_LENGTH
                ));
            }

            let pad_char = if context.arguments.len() >= 3 {
                let mut chars = context.arguments[2].chars();
                match (chars.next(), chars.next()) {
                    (Some(value), None) => value,
                    _ => {
                        return CommandResult::Error(
                            "Pad value must be a single character.".to_string(),
                        )
                    }
                }
            } else {
                ' '
            };

            let text_length = text.chars().count();
            let missing = length.saturating_sub(text_length);

            let mut result = String::new();
            for _ in 0..missing {
                result.push(pad_char);
            }
            result.push_str(text);

            CommandResult::Continue(Some(result))
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
