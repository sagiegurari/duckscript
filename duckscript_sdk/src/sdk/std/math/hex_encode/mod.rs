use crate::utils::pckg;
use crate::utils::state::get_handles_sub_state;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "HexEncode")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["hex_encode".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        let (as_string, value_index) =
            if context.arguments.first().map(String::as_str) == Some("--string") {
                (true, 1)
            } else {
                (false, 0)
            };

        if context.arguments.len() <= value_index {
            CommandResult::Error("Value not provided.".to_string())
        } else {
            let value = &context.arguments[value_index];

            if !as_string && value.starts_with("handle:") {
                let state = get_handles_sub_state(context.state);

                match state.get(value) {
                    Some(StateValue::ByteArray(binary)) => {
                        CommandResult::Continue(Some(to_hex(binary)))
                    }
                    Some(_) => CommandResult::Error("Invalid handle provided.".to_string()),
                    None => CommandResult::Error(format!("Array for handle: {} not found.", value)),
                }
            } else if !as_string {
                match value.parse::<u64>() {
                    // numeric value (existing behavior)
                    Ok(num) => CommandResult::Continue(Some(format!("{:#x}", num))),
                    // plain string value
                    Err(_) => CommandResult::Continue(Some(to_hex(value.as_bytes()))),
                }
            } else {
                CommandResult::Continue(Some(to_hex(value.as_bytes())))
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}

fn to_hex(binary: &[u8]) -> String {
    binary.iter().map(|byte| format!("{:02x}", byte)).collect()
}
