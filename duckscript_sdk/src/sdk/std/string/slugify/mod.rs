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
        pckg::concat(&self.package, "Slugify")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["slugify".to_string()]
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
            let mut pending_separator = false;

            for character in context.arguments[0].chars() {
                for lower in character.to_lowercase() {
                    if lower.is_alphanumeric() {
                        if pending_separator && !result.is_empty() {
                            result.push('-');
                        }
                        pending_separator = false;
                        result.push(lower);
                    } else {
                        pending_separator = true;
                    }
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
