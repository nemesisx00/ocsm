use freya::{i18n::t, radio::RadioChannel};
use serde::{Deserialize, Serialize};

use crate::traits::CharacterSheet;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, PartialOrd, Ord, Serialize)]
pub enum GameSystem
{
	#[default]
	None,
	
	// Chronicles of Darkness
	Cofd,
	Vtr2e,
}

impl<T: CharacterSheet> RadioChannel<T> for GameSystem {}

impl GameSystem
{
	pub fn translated(&self) -> String
	{
		return match self
		{
			GameSystem::Cofd => t!("cofd_systemLabel"),
			GameSystem::Vtr2e => t!("vtr2e_systemLabel"),
			
			_ => String::default(),
		};
	}
}
