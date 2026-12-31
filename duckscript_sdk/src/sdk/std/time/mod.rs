mod current_time;
mod date_add;
mod date_format;
mod date_parse;

use crate::utils::pckg;
use duckscript::types::command::Commands;
use duckscript::types::error::ScriptError;

static PACKAGE: &str = "time";

pub(crate) fn load(commands: &mut Commands, parent: &str) -> Result<(), ScriptError> {
    let package = pckg::concat(parent, PACKAGE);

    commands.set(current_time::create(&package))?;
    commands.set(date_add::create(&package))?;
    commands.set(date_format::create(&package))?;
    commands.set(date_parse::create(&package))?;

    Ok(())
}
