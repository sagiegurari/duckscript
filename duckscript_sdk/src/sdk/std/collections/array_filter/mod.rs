use crate::utils::pckg;
use crate::utils::state::{get_as_string, get_handles_sub_state, put_handle};
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

enum Predicate {
    Contains(String),
    Equals(String),
    StartsWith(String),
    EndsWith(String),
    NotEmpty,
    Empty,
}

impl Predicate {
    fn matches(&self, value: &str) -> bool {
        match self {
            Predicate::Contains(text) => value.contains(text.as_str()),
            Predicate::Equals(text) => value == text,
            Predicate::StartsWith(text) => value.starts_with(text.as_str()),
            Predicate::EndsWith(text) => value.ends_with(text.as_str()),
            Predicate::NotEmpty => !value.is_empty(),
            Predicate::Empty => value.is_empty(),
        }
    }
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "ArrayFilter")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["array_filter".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            return CommandResult::Error(
                "Array handle or filter predicate not provided.".to_string(),
            );
        }

        let predicate = match context.arguments[1].as_str() {
            "--contains" | "--equals" | "--starts_with" | "--ends_with" => {
                if context.arguments.len() < 3 {
                    return CommandResult::Error(format!(
                        "Missing value for {} predicate.",
                        context.arguments[1]
                    ));
                }
                if context.arguments.len() > 3 {
                    return CommandResult::Error("Too many arguments provided.".to_string());
                }
                let value = context.arguments[2].clone();
                match context.arguments[1].as_str() {
                    "--contains" => Predicate::Contains(value),
                    "--equals" => Predicate::Equals(value),
                    "--starts_with" => Predicate::StartsWith(value),
                    _ => Predicate::EndsWith(value),
                }
            }
            "--not_empty" | "--empty" => {
                if context.arguments.len() > 2 {
                    return CommandResult::Error("Too many arguments provided.".to_string());
                }
                if context.arguments[1] == "--not_empty" {
                    Predicate::NotEmpty
                } else {
                    Predicate::Empty
                }
            }
            other => {
                return CommandResult::Error(format!(
                    "Unknown filter predicate: {} provided.",
                    other
                ));
            }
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

        let mut filtered = vec![];
        for item in list {
            let text = match get_as_string(&item) {
                Ok(text) => text,
                Err(error) => return CommandResult::Error(error),
            };
            if predicate.matches(&text) {
                filtered.push(item);
            }
        }

        let key = put_handle(context.state, StateValue::List(filtered));
        CommandResult::Continue(Some(key))
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
