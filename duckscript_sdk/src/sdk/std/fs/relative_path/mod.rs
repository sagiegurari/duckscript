use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};
use std::path::{Component, Path};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

/// A path reduced lexically (without touching the file system) to an
/// optional prefix/root marker, a count of leading `..` components that
/// could not be resolved against preceding components, and the remaining
/// normal components.
struct NormalizedPath {
    prefix: Option<String>,
    rooted: bool,
    parents: usize,
    parts: Vec<String>,
}

fn normalize(path: &str) -> NormalizedPath {
    let mut normalized = NormalizedPath {
        prefix: None,
        rooted: false,
        parents: 0,
        parts: vec![],
    };

    for component in Path::new(path).components() {
        match component {
            Component::Prefix(prefix) => {
                normalized.prefix = Some(prefix.as_os_str().to_string_lossy().into_owned());
            }
            Component::RootDir => normalized.rooted = true,
            Component::CurDir => {}
            Component::ParentDir => {
                if normalized.parts.pop().is_none() && !normalized.rooted {
                    normalized.parents += 1;
                }
            }
            Component::Normal(part) => {
                normalized.parts.push(part.to_string_lossy().into_owned());
            }
        }
    }

    normalized
}

fn relative_path(path: &str, base: &str) -> Result<String, String> {
    let path = normalize(path);
    let base = normalize(base);

    if path.prefix != base.prefix || path.rooted != base.rooted {
        return Err(
            "Cannot create a relative path between an absolute and a relative path.".to_string(),
        );
    }

    if path.parents < base.parents {
        // The base is above the path's anchor, so reaching the path would
        // require the name of a directory above the current one, which is
        // not known lexically.
        return Err(
            "Cannot create a relative path when the base path has more leading .. components."
                .to_string(),
        );
    }

    let mut result: Vec<String> = vec![];

    if path.parents > base.parents {
        for _ in 0..(path.parents - base.parents + base.parts.len()) {
            result.push("..".to_string());
        }
        result.extend(path.parts);
    } else {
        let common = path
            .parts
            .iter()
            .zip(base.parts.iter())
            .take_while(|(path_part, base_part)| path_part == base_part)
            .count();

        for _ in common..base.parts.len() {
            result.push("..".to_string());
        }
        result.extend(path.parts.into_iter().skip(common));
    }

    if result.is_empty() {
        Ok(".".to_string())
    } else {
        Ok(result.join("/"))
    }
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "GetRelativePath")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["relative_path".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.len() < 2 {
            CommandResult::Error("Missing path and/or base path.".to_string())
        } else {
            match relative_path(&context.arguments[0], &context.arguments[1]) {
                Ok(result) => CommandResult::Continue(Some(result)),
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
