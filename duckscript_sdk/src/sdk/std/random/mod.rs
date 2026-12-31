mod range;
mod text;
mod uuid;

use crate::utils::pckg;
use duckscript::types::command::Commands;
use duckscript::types::error::ScriptError;

static PACKAGE: &str = "random";

pub(crate) fn load(commands: &mut Commands, parent: &str) -> Result<(), ScriptError> {
    let package = pckg::concat(parent, PACKAGE);

    commands.set(range::create(&package))?;
    commands.set(text::create(&package))?;
    commands.set(uuid::create(&package))?;

    Ok(())
}
