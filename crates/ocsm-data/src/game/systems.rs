use freya::i18n::t;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, PartialOrd, Ord, Serialize)]
pub enum GameSystem
{
	#[default]
	None,
	Cofd,
	//Vtr2e,
}

impl From<String> for GameSystem
{
	fn from(value: String) -> Self
	{
		return match value.as_str()
		{
			"Cofd" => Self::Cofd,
			//"Vtr2e" => Self::Vtr2e,
			_ => Self::None,
		};
	}
}

impl GameSystem
{
	pub fn translated(&self) -> String
	{
		return match self
		{
			GameSystem::Cofd => t!("cofd_systemLabel"),
			
			_ => String::default(),
		};
	}
}
