use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Dnd5eProficiency
{
	#[default]
	None,
	Proficient,
	Expertise,
}

impl Dnd5eProficiency
{
	/// Calculate the correct Proficiency Bonus value.
	pub fn bonus(&self, value: u8) -> u8
	{
		return match self
		{
			Dnd5eProficiency::Expertise => value * 2,
			Dnd5eProficiency::None => 0,
			Dnd5eProficiency::Proficient => value,
		}
	}
}
