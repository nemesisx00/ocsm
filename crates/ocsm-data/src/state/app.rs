use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::enums::ActiveContent;
use crate::game::GameSystem;
use super::RecentSheetEntry;

pub const AppStateFileName: &str = "appState.json";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AppState
{
	#[serde(skip)]
	pub activeContent: ActiveContent,
	
	#[serde(skip)]
	pub currentSavePath: Option<PathBuf>,
	
	#[serde(skip)]
	pub loadPath: Option<PathBuf>,
	
	#[serde(skip)]
	pub loadRequested: bool,
	
	#[serde(skip)]
	pub maxRecentSheets: usize,
	
	pub recentSheets: Vec<RecentSheetEntry>,
	
	#[serde(skip)]
	pub saveRequested: bool,
}

impl Default for AppState
{
	fn default() -> Self
	{
		return Self
		{
			activeContent: Default::default(),
			currentSavePath: Default::default(),
			loadPath: Default::default(),
			loadRequested: Default::default(),
			maxRecentSheets: 10,
			recentSheets: Default::default(),
			saveRequested: Default::default(),
		};
	}
}

impl From<AppConfig> for AppState
{
	fn from(value: AppConfig) -> Self
	{
		return Self
		{
			maxRecentSheets: value.maxRecentSheets,
			..Default::default()
		};
	}
}

impl AppState
{
	pub fn activate(&mut self, activeContent: impl Into<ActiveContent>)
	{
		self.activeContent = activeContent.into();
	}

	/// Add a new entry.
	/// 
	/// Once the maximum number of entries has been reached, adding more will remove the oldest entry.
	pub fn addRecentEntry(&mut self,
		filePath: impl Into<PathBuf>,
		gameSystem: impl Into<GameSystem>
	)
	{
		let entry = RecentSheetEntry::new(filePath, gameSystem);
		
		if let Some(mutEntry) = self.recentSheets.iter_mut()
			.find(|e| e.filePath == entry.filePath && e.gameSystem == entry.gameSystem)
		{
			mutEntry.timestamp = entry.timestamp;
		}
		else
		{
			while self.recentSheets.len() >= self.maxRecentSheets
			{
				self.recentSheets.sort();
				self.recentSheets.reverse();
				_ = self.recentSheets.pop();
			}
			
			self.recentSheets.push(entry);
		}
		
		self.recentSheets.sort();
		self.recentSheets.reverse();
	}

	pub fn truncateRecentSheets(&mut self)
	{
		self.recentSheets.sort();
		self.recentSheets.reverse();
		
		while self.recentSheets.len() > self.maxRecentSheets
		{
			_ = self.recentSheets.pop();
		}
	}
}
