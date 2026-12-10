use std::fs::{File, create_dir_all};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use directories::{BaseDirs, ProjectDirs};
use freya::radio::Radio;
use rfd::{AsyncFileDialog, FileDialog};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tracing::{error, info};

use crate::enums::DataChannel;
use crate::game::GameSystem;
use crate::io::{SaveFileKey, SaveFile, SaveFileExtension};
use crate::state::{AppState, AppStateFileName};
use crate::traits::CharacterSheet;

const Application: &str = "ocsm";
const Organization: &str = "";
const Qualifier: &str = "";

fn extractGameSystemFromJson(json: String) -> Result<GameSystem>
{
	let value: Value = serde_json::from_str(&json)?;
	let system: GameSystem = serde_json::from_value(value[SaveFileKey::GameSystem.as_ref()].clone())?;
	
	return Ok(system);
}

/// Get the configuration directory specific to this application.
pub fn getConfigDir(create: bool) -> Option<String>
{
	let dirs = ProjectDirs::from(Qualifier, Organization, Application)?;
	let path = dirs.config_dir().to_str()?.to_string();
	
	if create
	{
		_ = create_dir_all(&path);
	}
	
	return Some(path);
}

/// Get the data directory specific to this application.
pub fn getDataDir(create: bool) -> Option<String>
{
	let dirs = ProjectDirs::from(Qualifier, Organization, Application)?;
	let path = dirs.data_dir().to_str()?.to_string();
	
	if create
	{
		_ = create_dir_all(&path);
	}
	
	return Some(path);
}

pub fn loadFromAppDir<T: DeserializeOwned>(path: impl Into<PathBuf>) -> Result<T>
{
	let path = path.into();
	
	let file = File::open(&path)
		.context(format!("Failed to open file for reading at: {:?}", path))?;
	let mut reader = BufReader::new(file);
	
	let mut json = String::default();
	reader.read_to_string(&mut json)?;
	
	return Ok(serde_json::from_str(&json)?);
}

pub fn loadFromAppConfig<T: DeserializeOwned>(name: impl Into<String>) -> Result<T>
{
	if let Some(path) = getConfigDir(true)
	{
		let path = PathBuf::from(path)
			.join(name.into());
		
		return loadFromAppDir(path);
	}
	
	return Err(anyhow!("Unable to identify the path to the user's config directory"));
}

pub fn loadFromAppData<T: DeserializeOwned>(name: impl Into<String>) -> Result<T>
{
	if let Some(path) = getDataDir(true)
	{
		let path = PathBuf::from(path)
			.join(name.into());
		
		return loadFromAppDir(path);
	}
	
	return Err(anyhow!("Unable to identify the path to the user's app data directory"));
}

pub fn loadFromFile(path: impl Into<PathBuf>) -> Result<(GameSystem, String)>
{
	let path = path.into();
	let file = File::open(&path)
		.context(format!("Failed to open file for reading at: {:?}", path))?;
	let mut reader = BufReader::new(file);
	
	let mut json = String::default();
	reader.read_to_string(&mut json)?;

	let gameSystem = extractGameSystemFromJson(json.clone())?;
	
	return Ok((gameSystem, json));
}

pub fn loadFileChooser() -> Option<PathBuf>
{
	let dirs = BaseDirs::new()?;
	
	return FileDialog::new()
		.add_filter(SaveFileExtension, &[SaveFileExtension])
		.add_filter("json", &["json"])
		.set_directory(dirs.home_dir())
		.pick_file();
}

#[allow(unused)]
pub async fn loadFileChooserAsync() -> Option<PathBuf>
{
	let dirs = BaseDirs::new()?;
	
	let file = AsyncFileDialog::new()
		.add_filter(SaveFileExtension, &[SaveFileExtension])
		.add_filter("json", &["json"])
		.set_directory(dirs.home_dir())
		.pick_file()
		.await?;

	return Some(file.path().into());
}

pub fn saveAppState(
	appState: impl Into<Radio<AppState, DataChannel>>,
)
{
	match saveToAppData::<AppState>(AppStateFileName, appState.into().read().cloned())
	{
		Err(e) => error!("Error saving appState: {:?}", e),
		Ok(_) => info!("Saved appState"),
	}
}

pub fn saveFileChooser() -> Option<PathBuf>
{
	let dirs = BaseDirs::new()?;

	return FileDialog::new()
		.add_filter(SaveFileExtension, &[SaveFileExtension])
		.add_filter("json", &["json"])
		.set_directory(dirs.home_dir())
		.save_file();
}

#[allow(unused)]
pub async fn saveFileChooserAsync() -> Option<PathBuf>
{
	let dirs = BaseDirs::new()?;
	
	let file = AsyncFileDialog::new()
		.add_filter(SaveFileExtension, &[SaveFileExtension])
		.add_filter("json", &["json"])
		.set_directory(dirs.home_dir())
		.save_file()
		.await?;

	return Some(file.path().into());
}

pub fn saveSheetToFile<T>(
	saveFile: impl Into<SaveFile<T>>,
	path: impl Into<PathBuf>
) -> Result<()>
	where T: CharacterSheet + Serialize
{
	let path = path.into();
	let file = File::create(&path)
		.context(format!("Failed to open file for writing at: {:?}", path))?;
	
	let mut writer = BufWriter::new(file);
	let json = serde_json::to_string_pretty(&saveFile.into())?;
	_ = writer.write_all(json.as_bytes())
		.context(format!("Failed to write json to file at: {:?}", path))?;
	
	return Ok(());
}

fn saveToAppDir<T: Serialize>(
	path: impl Into<PathBuf>,
	data: impl Into<T>
) -> Result<()>
{
	let path = path.into();
	
	if !path.exists()
	{
		if let Some(dir) = path.parent()
		{
			create_dir_all(dir)?;
		}
	}
	
	let file = File::create(&path)
		.context(format!("Failed to open file for writing at: {:?}", path))?;
	
	let mut writer = BufWriter::new(file);
	let json = serde_json::to_string_pretty(&data.into())?;
	_ = writer.write_all(json.as_bytes())
		.context(format!("Failed to write json to file at: {:?}", path))?;
	
	return Ok(());
}

pub fn saveToAppConfig<T: Serialize>(
	name: impl Into<String>,
	data: impl Into<T>
) -> Result<()>
{
	if let Some(path) = getConfigDir(true)
	{
		let path = PathBuf::from(path)
			.join(name.into());
		
		return saveToAppDir(path, data);
	}

	return Err(anyhow!("Unable to identify the path to the user's config directory"));
}

pub fn saveToAppData<T: Serialize>(
	name: impl Into<String>,
	data: impl Into<T>
) -> Result<()>
{
	if let Some(path) = getDataDir(true)
	{
		let path = PathBuf::from(path)
			.join(name.into());
		
		return saveToAppDir(path, data);
	}
	
	return Err(anyhow!("Unable to identify the path to the user's app data directory"));
}
