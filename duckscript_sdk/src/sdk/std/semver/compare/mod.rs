use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use semver::Version;
use std::cmp::Ordering;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "Compare")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["semver_compare".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            CommandResult::Error("Missing semver values to compare.".to_string())
        } else {
            match Version::parse(&context.arguments[0]) {
                Ok(version1) => match Version::parse(&context.arguments[1]) {
                    Ok(version2) => {
                        // cmp_precedence ignores build metadata, as
                        // required by the semver specification.
                        let result = match version1.cmp_precedence(&version2) {
                            Ordering::Less => "-1",
                            Ordering::Equal => "0",
                            Ordering::Greater => "1",
                        };

                        CommandResult::Continue(Some(result.to_string()))
                    }
                    Err(error) => CommandResult::Error(error.to_string()),
                },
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
