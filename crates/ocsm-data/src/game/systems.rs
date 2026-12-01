use freya::i18n::t;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, PartialOrd, Ord, Serialize)]
pub enum GameSystem
{
	#[default]
	None,
	
	// Chronicles of Darkness
	Cofd,
	Vtr2e,
}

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
