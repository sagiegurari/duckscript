use crate::utils::pckg;
use crate::utils::state::put_handle;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use duckscript::types::runtime::StateValue;
use fsio::path::from_path::FromPath;
use glob::{MatchOptions, Pattern};
use std::path::{Path, PathBuf};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "GlobArray")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["glob_array".to_string(), "globarray".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.is_empty() {
            CommandResult::Error("Glob pattern not provided.".to_string())
        } else {
            match glob_paths(&context.arguments[0]) {
                Ok(paths) => {
                    let array = paths
                        .iter()
                        .map(|path| StateValue::String(FromPath::from_path(path)))
                        .collect();

                    let key = put_handle(context.state, StateValue::List(array));

                    CommandResult::Continue(Some(key))
                }
                Err(error) => CommandResult::Error(error),
            }
        }
    }
}

pub(crate) fn create(package: &str) -> Box<dyn Command> {
    Box::new(CommandImpl {
        package: package.to_string(),
    })
}

fn glob_paths(pattern_text: &str) -> Result<Vec<PathBuf>, String> {
    let pattern = Pattern::new(pattern_text).map_err(|error| error.to_string())?;
    let mut options = MatchOptions::new();
    // * must not cross path separators (only ** is recursive), matching
    // the glob crate iteration behavior glob_array had before #281
    options.require_literal_separator = true;

    // longest leading path without magic characters is the walk root;
    // symlinks are not followed, so cyclic links cannot recurse forever (#281)
    let mut root = PathBuf::new();
    for component in Path::new(pattern_text).components() {
        let text = component.as_os_str().to_string_lossy();
        if text.contains('*') || text.contains('?') || text.contains('[') {
            break;
        }
        root.push(component.as_os_str());
    }
    if root.as_os_str().is_empty() {
        root.push(".");
    }

    let mut results = vec![];
    if !root.exists() {
        return Ok(results);
    }
    if root.is_file() || root.is_dir() && !pattern_text.contains(['*', '?', '[']) {
        if pattern.matches_path_with(&root, options) {
            results.push(strip_current_dir(root));
        }
        return Ok(results);
    }

    for entry in walkdir::WalkDir::new(&root).follow_links(false) {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path().to_path_buf();
        if path == root {
            continue;
        }
        if pattern.matches_path_with(&path, options) {
            results.push(strip_current_dir(path));
        }
    }

    results.sort();
    Ok(results)
}

fn strip_current_dir(path: PathBuf) -> PathBuf {
    // match the old glob crate output, which dropped the leading ./
    path.strip_prefix(".")
        .map(|stripped| stripped.to_path_buf())
        .unwrap_or(path)
}
