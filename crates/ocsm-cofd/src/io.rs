use std::path::PathBuf;

use anyhow::Result;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::io::SaveFileKey;
use data::state::AppState;
use freya::prelude::WritableUtils;
use freya::radio::Radio;
use serde_json::Value;

use crate::data::sheet::CofdSheet;

pub fn loadCofdSheet(
	json: String,
	chosenPath: impl Into<PathBuf>,
	appState: impl Into<Radio<AppState, DataChannel>>,
	cofdSheet: impl Into<Radio<CofdSheet, GameSystem>>,
) -> Result<()>
{
	let mut appState = appState.into();
	let mut cofdSheet = cofdSheet.into();
	
	let value: Value = serde_json::from_str(&json)?;
	let sheet = serde_json::from_value(value[SaveFileKey::Sheet.as_ref()].clone())?;
	
	cofdSheet.set(sheet);
	appState.write().currentSavePath = Some(chosenPath.into());
	appState.write().activate(GameSystem::Cofd);
	
	return Ok(());
}
