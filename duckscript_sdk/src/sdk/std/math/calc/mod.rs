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
        pckg::concat(&self.package, "Calc")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["calc".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.is_empty() {
            CommandResult::Error("Missing input.".to_string())
        } else {
            let operation = context.arguments.join(" ");

            match evalexpr::eval_number(&operation) {
                Ok(value) => CommandResult::Continue(Some(value.to_string())),
                Err(_) => match evalexpr::eval_boolean(&operation) {
                    Ok(value) => CommandResult::Continue(Some(value.to_string())),
                    Err(error) => CommandResult::Error(error.to_string()),
                },
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
