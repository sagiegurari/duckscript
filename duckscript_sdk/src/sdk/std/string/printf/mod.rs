use crate::utils::pckg;
use duckscript::types::command::{Command, CommandInvocationContext, CommandResult};

#[cfg(test)]
#[path = "./mod_test.rs"]
mod mod_test;

#[derive(Clone)]
pub(crate) struct CommandImpl {
    package: String,
}

fn format_value(spec: char, precision: Option<usize>, value: &str) -> Result<String, String> {
    match spec {
        's' => Ok(match precision {
            Some(limit) => value.chars().take(limit).collect(),
            None => value.to_string(),
        }),
        'd' | 'i' => value
            .parse::<i64>()
            .map(|number| number.to_string())
            .map_err(|_| format!("Invalid integer value: {}", value)),
        'f' => value
            .parse::<f64>()
            .map(|number| format!("{:.*}", precision.unwrap_or(6), number))
            .map_err(|_| format!("Invalid numeric value: {}", value)),
        _ => Err(format!("Unsupported format specifier: %{}", spec)),
    }
}

pub(crate) fn printf(format: &str, arguments: &[String]) -> Result<String, String> {
    let mut result = String::new();
    let mut chars = format.chars().peekable();
    let mut arg_index = 0;

    while let Some(next_char) = chars.next() {
        if next_char != '%' {
            result.push(next_char);
            continue;
        }

        // optional flags / width are parsed but only precision is applied
        let mut precision: Option<usize> = None;
        let mut spec: Option<char> = None;
        while let Some(&peeked) = chars.peek() {
            if peeked == '%' && spec.is_none() && precision.is_none() {
                chars.next();
                spec = Some('%');
                break;
            } else if peeked.is_ascii_digit() || peeked == '-' || peeked == '+' || peeked == ' ' {
                chars.next();
            } else if peeked == '.' {
                chars.next();
                let mut digits = String::new();
                while let Some(&digit) = chars.peek() {
                    if digit.is_ascii_digit() {
                        digits.push(digit);
                        chars.next();
                    } else {
                        break;
                    }
                }
                precision = digits.parse().ok();
            } else {
                spec = chars.next();
                break;
            }
        }

        match spec {
            Some('%') => result.push('%'),
            Some(spec_char) => {
                if arg_index >= arguments.len() {
                    return Err("Not enough arguments for format string.".to_string());
                }
                result.push_str(&format_value(spec_char, precision, &arguments[arg_index])?);
                arg_index += 1;
            }
            None => return Err("Incomplete format specifier.".to_string()),
        }
    }

    if arg_index < arguments.len() {
        return Err("Too many arguments for format string.".to_string());
    }

    Ok(result)
}

impl Command for CommandImpl {
    fn name(&self) -> String {
        pckg::concat(&self.package, "Printf")
    }

    fn aliases(&self) -> Vec<String> {
        vec!["printf".to_string()]
    }

    fn help(&self) -> String {
        include_str!("help.md").to_string()
    }

    fn clone_and_box(&self) -> Box<dyn Command> {
        Box::new((*self).clone())
    }

    fn run(&self, context: CommandInvocationContext) -> CommandResult {
        if context.arguments.is_empty() {
            CommandResult::Error("Missing format string.".to_string())
        } else {
            match printf(&context.arguments[0], &context.arguments[1..]) {
                Ok(value) => CommandResult::Continue(Some(value)),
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
