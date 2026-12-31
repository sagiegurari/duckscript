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
        pckg::concat(&self.package, "TitleCase")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["titlecase".to_string()]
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
            let mut result = String::with_capacity(context.arguments[0].len());
            let mut first_letter = true;

            for character in context.arguments[0].chars() {
                if character.is_whitespace() {
                    first_letter = true;
                    result.push(character);
                } else if character.is_alphabetic() {
                    if first_letter {
                        result.extend(character.to_uppercase());
                        first_letter = false;
                    } else {
                        result.extend(character.to_lowercase());
                    }
                } else {
                    result.push(character);
                }
            }

            CommandResult::Continue(Some(result))
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
