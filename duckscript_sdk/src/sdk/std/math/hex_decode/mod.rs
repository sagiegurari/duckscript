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
        let (as_string, value_index) =
            if context.arguments.first().map(String::as_str) == Some("--string") {
                (true, 1)
            } else {
                (false, 0)
            };

        if context.arguments.len() <= value_index {
            CommandResult::Error("Value not provided.".to_string())
        } else if as_string {
            match from_hex(&context.arguments[value_index]) {
                Ok(binary) => match String::from_utf8(binary) {
                    Ok(text) => CommandResult::Continue(Some(text)),
                    Err(error) => CommandResult::Error(error.to_string()),
                },
                Err(error) => CommandResult::Error(error),
            }
        } else {
            match u64::from_str_radix(context.arguments[value_index].trim_start_matches("0x"), 16) {
                Ok(num) => CommandResult::Continue(Some(num.to_string())),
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

fn from_hex(text: &str) -> Result<Vec<u8>, String> {
    let text = text.trim_start_matches("0x");

    if !text.len().is_multiple_of(2) {
        return Err("Hex string must have an even number of characters.".to_string());
    }

    (0..text.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&text[index..index + 2], 16).map_err(|error| error.to_string())
        })
        .collect()
}
