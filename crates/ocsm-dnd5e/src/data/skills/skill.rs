use serde::{Deserialize, Serialize};

use crate::data::proficiency::Dnd5eProficiency;
use super::enums::Dnd5eSkillName;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eSkill
{
	pub proficiency: Dnd5eProficiency,
	pub skill: Dnd5eSkillName,
}

impl From<Dnd5eSkillName> for Dnd5eSkill
{
	fn from(value: Dnd5eSkillName) -> Self
	{
		return Self
		{
			proficiency: Default::default(),
			skill: value,
		}
	}
}
