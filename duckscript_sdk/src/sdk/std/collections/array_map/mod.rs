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

enum Transform {
    Uppercase,
    Lowercase,
    Trim,
    Prefix(String),
    Suffix(String),
}

impl Transform {
    fn apply(&self, value: &str) -> String {
        match self {
            Transform::Uppercase => value.to_uppercase(),
            Transform::Lowercase => value.to_lowercase(),
            Transform::Trim => value.trim().to_string(),
            Transform::Prefix(text) => format!("{}{}", text, value),
            Transform::Suffix(text) => format!("{}{}", value, text),
        }
    }
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "ArrayMap")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["array_map".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            return CommandResult::Error("Array handle or map transform not provided.".to_string());
        }

        let transform = match context.arguments[1].as_str() {
            "--uppercase" | "--lowercase" | "--trim" => {
                if context.arguments.len() > 2 {
                    return CommandResult::Error("Too many arguments provided.".to_string());
                }
                match context.arguments[1].as_str() {
                    "--uppercase" => Transform::Uppercase,
                    "--lowercase" => Transform::Lowercase,
                    _ => Transform::Trim,
                }
            }
            "--prefix" | "--suffix" => {
                if context.arguments.len() < 3 {
                    return CommandResult::Error(format!(
                        "Missing value for {} transform.",
                        context.arguments[1]
                    ));
                }
                if context.arguments.len() > 3 {
                    return CommandResult::Error("Too many arguments provided.".to_string());
                }
                let value = context.arguments[2].clone();
                if context.arguments[1] == "--prefix" {
                    Transform::Prefix(value)
                } else {
                    Transform::Suffix(value)
                }
            }
            other => {
                return CommandResult::Error(format!("Unknown map transform: {} provided.", other));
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

        let mut mapped = vec![];
        for item in &list {
            let text = match get_as_string(item) {
                Ok(text) => text,
                Err(error) => return CommandResult::Error(error),
            };
            mapped.push(StateValue::String(transform.apply(&text)));
        }

        let key = put_handle(context.state, StateValue::List(mapped));
        CommandResult::Continue(Some(key))
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
