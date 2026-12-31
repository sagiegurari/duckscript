use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "HexDecode")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["hex_decode".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.is_empty() {
            CommandResult::Error("No arguments provided.".to_string())
        } else {
            let text = &context.arguments[0];

            if text.len() % 2 != 0 {
                return CommandResult::Error(
                    "Invalid hexadecimal value, odd number of characters.".to_string(),
                );
            }

            let mut bytes = Vec::with_capacity(text.len() / 2);
            let chars = text.as_bytes();
            let mut index = 0;
            while index < chars.len() {
                let high = match (chars[index] as char).to_digit(16) {
                    Some(value) => value,
                    None => {
                        return CommandResult::Error(
                            "Invalid hexadecimal value provided.".to_string(),
                        )
                    }
                };
                let low = match (chars[index + 1] as char).to_digit(16) {
                    Some(value) => value,
                    None => {
                        return CommandResult::Error(
                            "Invalid hexadecimal value provided.".to_string(),
                        )
                    }
                };

                bytes.push(((high << 4) | low) as u8);
                index += 2;
            }

            match String::from_utf8(bytes) {
                Ok(value) => CommandResult::Continue(Some(value)),
                Err(error) => CommandResult::Error(error.to_string()),
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
