use crate::utils::pckg;
use crate::utils::state::put_handle;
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
        pckg::concat(&self.package, "RegexCaptures")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["regex_captures".to_string()]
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
            match regex::Regex::new(&context.arguments[1]) {
                Ok(expression) => {
                    let mut array = vec![];

                    if let Some(captures) = expression.captures(&context.arguments[0]) {
                        for group in captures.iter() {
                            let value = match group {
                                Some(group_match) => group_match.as_str().to_string(),
                                None => "".to_string(),
                            };
                            array.push(StateValue::String(value));
                        }
                    }

                    let key = put_handle(context.state, StateValue::List(array));

                    CommandResult::Continue(Some(key))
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
