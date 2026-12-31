use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use semver::{Version, VersionReq};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "Matches")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["semver_matches".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            CommandResult::Error("Missing semver value and/or version requirement.".to_string())
        } else {
            match Version::parse(&context.arguments[0]) {
                Ok(version) => {
                    // Join the remaining arguments so requirements with
                    // spaces, such as ">=1.2.0, <2.0.0", can be provided
                    // without quoting.
                    let requirement = context.arguments[1..].join(" ");

                    match VersionReq::parse(&requirement) {
                        Ok(requirement) => {
                            let result = requirement.matches(&version);

                            CommandResult::Continue(Some(result.to_string()))
                        }
                        Err(error) => CommandResult::Error(error.to_string()),
                    }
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
