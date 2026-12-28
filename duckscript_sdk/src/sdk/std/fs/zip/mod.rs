mod unzip;
// The package directory is named after its primary command (`zip`), matching the
// other command packages; renaming the inner module would churn the directory
// layout and test imports for no behaviour change.
#[allow(clippy::module_inception)]
mod zip;

use crate::utils::pckg;
use duckscript::types::command::Commands;
use duckscript::types::error::ScriptError;

static PACKAGE: &str = "zip";

pub(crate) fn load(commands: &mut Commands, parent: &str) -> Result<(), ScriptError> {
    let package = pckg::concat(parent, PACKAGE);

    commands.set(unzip::create(&package))?;
    commands.set(zip::create(&package))?;

    Ok(())
}
