use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::BaseDirs;
use rfd::{AsyncFileDialog, FileDialog};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::io::{SaveFile, SaveFileExtension};
use crate::traits::CharacterSheet;

pub fn loadFromFile<'a, T>(path: impl Into<PathBuf>) -> Result<SaveFile<T>>
	where T: CharacterSheet + DeserializeOwned
{
	let path = path.into();
	let file = File::open(&path)
		.context(format!("Failed to open file for reading at: {:?}", path))?;
	let mut reader = BufReader::new(file);
	
	let mut json = String::default();
	reader.read_to_string(&mut json)?;
	
	return Ok(serde_json::from_str::<SaveFile<T>>(&json)?);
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

pub fn saveToFile<T>(sheet: impl Into<SaveFile<T>>, path: impl Into<PathBuf>) -> Result<()>
	where T: CharacterSheet + Serialize
{
	let path = path.into();
	let file = File::create(&path)
		.context(format!("Failed to open file for writing at: {:?}", path))?;
	
	let mut writer = BufWriter::new(file);
	let json = serde_json::to_string_pretty(&sheet.into())?;
	_ = writer.write_all(json.as_bytes())
		.context(format!("Failed to write json to file at: {:?}", path))?;
	
	return Ok(());
}
