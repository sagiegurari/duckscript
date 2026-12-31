use crate::utils::pckg;
use crate::utils::state::{get_handles_sub_state, mutate_map};
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;
use std::collections::HashMap;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "MapMerge")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["map_merge".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.is_empty() {
            return CommandResult::Error("Map handle not provided.".to_string());
        }
        if context.arguments.len() < 2 {
            return CommandResult::Error("Source map handle not provided.".to_string());
        }

        // Clone all source maps first (validating them) so a bad source
        // does not leave the target partially merged, and so merging a
        // map into itself works.
        let sources: Vec<HashMap<String, StateValue>> = {
            let state = get_handles_sub_state(context.state);
            let mut sources = vec![];
            for source_key in &context.arguments[1..] {
                match state.get(source_key) {
                    Some(StateValue::SubState(map)) => sources.push(map.clone()),
                    Some(_) => {
                        return CommandResult::Error("Invalid handle provided.".to_string());
                    }
                    None => {
                        return CommandResult::Error(format!(
                            "Map for handle: {} not found.",
                            source_key
                        ));
                    }
                }
            }
            sources
        };

        let state = get_handles_sub_state(context.state);
        let key = context.arguments[0].clone();

        let result = mutate_map(key, state, |map| {
            for source in &sources {
                for (item_key, value) in source {
                    map.insert(item_key.clone(), value.clone());
                }
            }
            Ok(None)
        });

        match result {
            Ok(_) => CommandResult::Continue(Some("true".to_string())),
            Err(error) => CommandResult::Error(error),
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}
