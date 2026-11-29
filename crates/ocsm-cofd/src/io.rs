use std::path::PathBuf;

use anyhow::Result;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::io::{SaveFile, SaveFileKey, saveAppState, saveSheetToFile};
use data::state::AppState;
use freya::prelude::WritableUtils;
use freya::radio::Radio;
use serde_json::Value;
use tracing::{error, info};

use crate::data::CofdSheet;

pub fn loadCofdSheet(
	json: String,
	chosenPath: impl Into<PathBuf>,
	appState: impl Into<Radio<AppState, DataChannel>>,
	cofdSheet: impl Into<Radio<CofdSheet, GameSystem>>,
) -> Result<()>
{
	let mut appState = appState.into();
	let chosenPath = chosenPath.into();
	let mut cofdSheet = cofdSheet.into();
	
	let value: Value = serde_json::from_str(&json)?;
	let sheet = serde_json::from_value(value[SaveFileKey::Sheet.as_ref()].clone())?;
	
	cofdSheet.set(sheet);
	appState.write().currentSavePath = Some(chosenPath.clone());
	appState.write().activate(GameSystem::Cofd);
	appState.write().addRecentEntry(chosenPath, GameSystem::Cofd);
	saveAppState(appState.clone());
	
	return Ok(());
}

/// Save the current sheet data to file if a save has been requested (`appState.read().saveRequested == true`).
pub fn saveCofdSheet(
	appState: impl Into<Radio<AppState, DataChannel>>,
	cofdSheet: impl Into<Radio<CofdSheet, GameSystem>>,
	chosenPath: impl Into<PathBuf>,
)
{
	let mut appState = appState.into();
	let chosenPath = chosenPath.into();
	
	info!("Saving Chronicles of Darkness sheet");
	let sheet = cofdSheet.into().read().clone();
	
	match saveSheetToFile::<CofdSheet>(
		SaveFile::<CofdSheet>::new(GameSystem::Cofd, sheet),
		chosenPath.clone()
	)
	{
		Err(e) => error!("Failed to save sheet: {:?}", e),
		
		Ok(_) => {
			info!("Succeeded in saving sheet");
			appState.write().addRecentEntry(chosenPath.clone(), GameSystem::Cofd);
			saveAppState(appState.clone());
			appState.write().currentSavePath = Some(chosenPath);
		}
	}
}
