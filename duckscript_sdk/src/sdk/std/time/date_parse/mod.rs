use crate::utils::pckg;
use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime};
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
        pckg::concat(&self.package, "DateParse")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["date_parse".to_string()]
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
            let text = &context.arguments[0];
            let format = &context.arguments[1];

            // A format with a timezone offset is converted to UTC, a format
            // without one is taken as UTC, and a date only format is taken
            // as midnight UTC at the start of that date.
            let timestamp_ms = DateTime::parse_from_str(text, format)
                .map(|date_time| date_time.timestamp_millis())
                .or_else(|_| {
                    NaiveDateTime::parse_from_str(text, format)
                        .map(|date_time| date_time.and_utc().timestamp_millis())
                })
                .or_else(|_| {
                    NaiveDate::parse_from_str(text, format)
                        .map(|date| date.and_time(NaiveTime::MIN).and_utc().timestamp_millis())
                });

            match timestamp_ms {
                Ok(timestamp_ms) => CommandResult::Continue(Some(timestamp_ms.to_string())),
                Err(error) => CommandResult::Error(format!(
                    "Unable to parse value: {} with format: {} - {}",
                    text, format, error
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
