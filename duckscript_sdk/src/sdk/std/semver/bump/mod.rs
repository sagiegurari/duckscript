use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use semver::{BuildMetadata, Prerelease, Version};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "Bump")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["semver_bump".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            CommandResult::Error("Missing semver value and/or bump type.".to_string())
        } else {
            match Version::parse(&context.arguments[0]) {
                Ok(mut version) => {
                    let bumped = match context.arguments[1].to_lowercase().as_str() {
                        "major" => version.major.checked_add(1).map(|major| {
                            version.major = major;
                            version.minor = 0;
                            version.patch = 0;
                        }),
                        "minor" => version.minor.checked_add(1).map(|minor| {
                            version.minor = minor;
                            version.patch = 0;
                        }),
                        "patch" => version.patch.checked_add(1).map(|patch| {
                            version.patch = patch;
                        }),
                        _ => {
                            return CommandResult::Error(format!(
                                "Invalid bump type: {}. Expected major, minor or patch.",
                                context.arguments[1]
                            ));
                        }
                    };

                    match bumped {
                        Some(()) => {
                            version.pre = Prerelease::EMPTY;
                            version.build = BuildMetadata::EMPTY;

                            CommandResult::Continue(Some(version.to_string()))
                        }
                        None => CommandResult::Error(format!(
                            "Cannot bump {} version: {}",
                            context.arguments[1].to_lowercase(),
                            context.arguments[0]
                        )),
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
