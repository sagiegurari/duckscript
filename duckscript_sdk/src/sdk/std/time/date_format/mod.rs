use crate::utils::pckg;
use chrono::{DateTime, Utc};
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use std::fmt::Write;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "DateFormat")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["date_format".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() != 2 {
            CommandResult::Error("Two arguments are required.".to_string())
        } else {
            match context.arguments[0].parse::<i64>() {
                Ok(timestamp_ms) => match DateTime::<Utc>::from_timestamp_millis(timestamp_ms) {
                    Some(date_time) => {
                        // write! (instead of to_string()) so an invalid format
                        // specifier returns an error instead of panicking.
                        let mut result = String::new();
                        match write!(result, "{}", date_time.format(&context.arguments[1])) {
                            Ok(()) => CommandResult::Continue(Some(result)),
                            Err(_) => CommandResult::Error(format!(
                                "Invalid format: {} provided.",
                                context.arguments[1]
                            )),
                        }
                    }
                    None => CommandResult::Error(format!(
                        "Timestamp out of range: {} provided.",
                        timestamp_ms
                    )),
                },
                Err(_) => CommandResult::Error(format!(
                    "Non numeric timestamp value: {} provided.",
                    context.arguments[0]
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
