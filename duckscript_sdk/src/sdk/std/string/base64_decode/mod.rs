use crate::utils::pckg;
use crate::utils::state::put_handle;
use base64::Engine;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "Base64Decode")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["base64_decode".to_string()]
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
        } else {
            match base64::engine::general_purpose::STANDARD.decode(&context.arguments[value_index])
            {
                Ok(binary) => {
                    if as_string {
                        match String::from_utf8(binary) {
                            Ok(text) => CommandResult::Continue(Some(text)),
                            Err(error) => CommandResult::Error(error.to_string()),
                        }
                    } else {
                        let key = put_handle(context.state, StateValue::ByteArray(binary));

                        CommandResult::Continue(Some(key))
                    }
                }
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
