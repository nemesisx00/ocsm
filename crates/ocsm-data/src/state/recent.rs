use std::cmp::Ordering;
use std::path::PathBuf;

use jiff::{ZonedDateTime, tz::TimeZone};
use serde::{Deserialize, Serialize};

use crate::game::GameSystem;

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, Serialize)]
pub struct RecentSheetEntry
{
	pub filePath: PathBuf,
	pub gameSystem: GameSystem,
	pub timestamp: ZonedDateTime,
}

impl PartialOrd for RecentSheetEntry
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		// Reverse chronological order
		return other.timestamp.partial_cmp(&self.timestamp);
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
			timestamp: ZonedDateTime::now()
				.with_time_zone(TimeZone::UTC),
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
