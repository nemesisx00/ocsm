use serde::{Deserialize, Serialize};

use crate::data::proficiency::Dnd5eProficiency;
use super::Dnd5eAbility;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eAbilityScore
{
	pub attribute: Dnd5eAbility,
	
	/// Saving Throw proficiency
	pub proficiency: Dnd5eProficiency,

	pub value: u8,
}

impl From<Dnd5eAbility> for Dnd5eAbilityScore
{
	fn from(value: Dnd5eAbility) -> Self
	{
		return Self
		{
			attribute: value,
			proficiency: Default::default(),
			value: Self::DefaultValue,
		}
	}
}

impl Dnd5eAbilityScore
{
	pub const DefaultValue: u8 = 10;

	/// Calculate the Ability Modifier
	pub fn modifier(&self) -> i8
	{
		return (self.value / 2) as i8 - 5
	}
}
