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
        pckg::concat(&self.package, "DateAdd")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["date_add".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() != 3 {
            CommandResult::Error("Three arguments are required.".to_string())
        } else {
            let unit_ms = match context.arguments[2].as_str() {
                "ms" => Some(1_i64),
                "seconds" => Some(1_000),
                "minutes" => Some(60_000),
                "hours" => Some(3_600_000),
                "days" => Some(86_400_000),
                "weeks" => Some(604_800_000),
                _ => None,
            };

            match unit_ms {
                None => CommandResult::Error(format!(
                    "Invalid unit: {} provided. Supported units are: ms, seconds, minutes, hours, days, weeks.",
                    context.arguments[2]
                )),
                Some(unit_ms) => {
                    match (
                        context.arguments[0].parse::<i64>(),
                        context.arguments[1].parse::<i64>(),
                    ) {
                        (Ok(timestamp_ms), Ok(amount)) => {
                            match amount
                                .checked_mul(unit_ms)
                                .and_then(|offset_ms| timestamp_ms.checked_add(offset_ms))
                            {
                                Some(result) => {
                                    CommandResult::Continue(Some(result.to_string()))
                                }
                                None => CommandResult::Error(format!(
                                    "Result out of range for timestamp: {} amount: {} unit: {} provided.",
                                    timestamp_ms, amount, context.arguments[2]
                                )),
                            }
                        }
                        (Err(_), _) => CommandResult::Error(format!(
                            "Non numeric timestamp value: {} provided.",
                            context.arguments[0]
                        )),
                        (_, Err(_)) => CommandResult::Error(format!(
                            "Non numeric amount value: {} provided.",
                            context.arguments[1]
                        )),
                    }
                }
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
