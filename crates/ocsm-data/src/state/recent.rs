use std::cmp::Ordering;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::game::GameSystem;

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, Serialize)]
pub struct RecentSheetEntry
{
	pub filePath: PathBuf,
	pub gameSystem: GameSystem,
	pub timestamp: DateTime<Utc>,
}

impl PartialOrd for RecentSheetEntry
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return self.timestamp.partial_cmp(&other.timestamp);
	}
}

impl RecentSheetEntry
{
	pub fn new(
		filePath: impl Into<PathBuf>,
		gameSystem: impl Into<GameSystem>
	) -> Self
	{
		return Self
		{
			filePath: filePath.into(),
			gameSystem: gameSystem.into(),
			timestamp: Utc::now(),
		};
	}
	
	pub fn validate(&self) -> bool
	{
		return match self.filePath.try_exists()
		{
			Err(e) => {
				println!("{:?}", e);
				false
			},
			Ok(result) => result,
		};
	}
}
