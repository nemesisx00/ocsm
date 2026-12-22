use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Dnd5eAbility
{
	#[default]
	Charisma,
	Constitution,
	Dexterity,
	Intelligence,
	Strength,
	Wisdom,
}

impl Dnd5eAbility
{
	pub fn short(&self) -> &str
	{
		return &self.as_ref()[0..3];
	}
}
