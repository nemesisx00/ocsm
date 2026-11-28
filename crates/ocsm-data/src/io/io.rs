use std::fs::{File, create_dir_all};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};
use directories::BaseDirs;
use rfd::{AsyncFileDialog, FileDialog};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::constants::AppDirName;
use crate::game::GameSystem;
use crate::io::{SaveFileKey, SaveFile, SaveFileExtension};
use crate::traits::CharacterSheet;

fn extractGameSystemFromJson(json: String) -> Result<GameSystem>
{
	let value: Value = serde_json::from_str(&json)?;
	let system: GameSystem = serde_json::from_value(value[SaveFileKey::GameSystem.as_ref()].clone())?;
	
	return Ok(system);
}

pub fn loadAppDataFromFile<T: DeserializeOwned>(name: impl Into<String>) -> Result<T>
{
	if let Some(dirs) = BaseDirs::new()
	{
		let path = dirs.config_dir()
			.join(AppDirName)
			.join(name.into())
			.to_path_buf();
		
		let file = File::open(&path)
			.context(format!("Failed to open file for reading at: {:?}", path))?;
		let mut reader = BufReader::new(file);
		
		let mut json = String::default();
		reader.read_to_string(&mut json)?;
	
		return Ok(serde_json::from_str(&json)?);
	}
	
	return Err(anyhow!("Unable to identify the path to the user's config directory"));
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

pub fn saveToFile<T>(saveFile: impl Into<SaveFile<T>>, path: impl Into<PathBuf>) -> Result<()>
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

pub fn saveAppDataToFile<T: Serialize>(name: impl Into<String>, data: impl Into<T>) -> Result<()>
{
	if let Some(dirs) = BaseDirs::new()
	{
		let path = dirs.config_dir()
			.join(AppDirName)
			.join(name.into())
			.to_path_buf();
		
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
	
	return Err(anyhow!("Unable to identify the path to the user's config directory"));
}
