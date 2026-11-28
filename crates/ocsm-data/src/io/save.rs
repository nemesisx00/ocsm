use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

use crate::game::GameSystem;
use crate::traits::CharacterSheet;

pub const SaveFileExtension: &str = "ocsf";

#[derive(AsRefStr, Clone, Copy, Debug)]
pub enum SaveFileKey
{
	#[strum(to_string = "gameSystem")]
	GameSystem,
	
	#[strum(to_string = "sheet")]
	Sheet,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SaveFile<T: CharacterSheet>
{
	gameSystem: GameSystem,
	sheet: T,
}

impl<T: CharacterSheet> SaveFile<T>
{
	pub fn new(gameSystem: impl Into<GameSystem>, sheet: impl Into<T>) -> Self
	{
		return Self
		{
			gameSystem: gameSystem.into(),
			sheet: sheet.into(),
		};
	}
}
