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

use crate::data::Vtr2eSheet;

pub fn loadVtr2eSheet(
	json: String,
	chosenPath: impl Into<PathBuf>,
	appState: impl Into<Radio<AppState, DataChannel>>,
	vtr2eSheet: impl Into<Radio<Vtr2eSheet, GameSystem>>,
) -> Result<()>
{
	let mut appState = appState.into();
	let chosenPath = chosenPath.into();
	let mut vtr2eSheet = vtr2eSheet.into();
	
	let value: Value = serde_json::from_str(&json)?;
	let sheet = serde_json::from_value(value[SaveFileKey::Sheet.as_ref()].clone())?;
	
	vtr2eSheet.set(sheet);
	appState.write().currentSavePath = Some(chosenPath.clone());
	appState.write().activate(GameSystem::Vtr2e);
	appState.write().addRecentEntry(chosenPath, GameSystem::Vtr2e);
	saveAppState(appState.clone());
	
	return Ok(());
}

/// Save the current sheet data to file if a save has been requested (`appState.read().saveRequested == true`).
pub fn saveVtr2eSheet(
	appState: impl Into<Radio<AppState, DataChannel>>,
	vtr2eSheet: impl Into<Radio<Vtr2eSheet, GameSystem>>,
	chosenPath: impl Into<PathBuf>,
)
{
	let mut appState = appState.into();
	let chosenPath = chosenPath.into();
	
	info!("Saving Vampire: the Requiem 2nd Edition sheet");
	let mut sheet = vtr2eSheet.into().read().clone();
	sheet.deduplicateDisciplines();
	
	match saveSheetToFile::<Vtr2eSheet>(
		SaveFile::<Vtr2eSheet>::new(GameSystem::Vtr2e, sheet),
		chosenPath.clone()
	)
	{
		Err(e) => error!("Failed to save sheet: {:?}", e),
		
		Ok(_) => {
			info!("Succeeded in saving sheet");
			appState.write().addRecentEntry(chosenPath.clone(), GameSystem::Vtr2e);
			saveAppState(appState.clone());
			appState.write().currentSavePath = Some(chosenPath);
		}
	}
}
