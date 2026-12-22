use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

use crate::data::abilities::Dnd5eAbility;

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Dnd5eSkillName
{
	#[default]
	Acrobatics,
	
	#[strum(to_string = "Animal Handling")]
	AnimalHandling,
	
	Arcana,
	Athletics,
	Deception,
	History,
	Insight,
	Intimidation,
	Investigation,
	Medicine,
	Nature,
	Perception,
	Performance,
	Persuasion,
	Religion,
	
	#[strum(to_string = "Sleight of Hand")]
	SleightOfHand,

	Stealth,
	Survival,
}

impl Dnd5eSkillName
{
	pub fn attribute(&self) -> Dnd5eAbility
	{
		return match self
		{
			Self::Deception
			| Self::Intimidation
			| Self::Performance
			| Self::Persuasion => Dnd5eAbility::Charisma,
			
			Self::Acrobatics
			| Self::SleightOfHand
			| Self::Stealth => Dnd5eAbility::Dexterity,

			Self::Arcana
			| Self::History
			| Self::Investigation
			| Self::Nature
			| Self::Religion => Dnd5eAbility::Intelligence,

			Self::Athletics => Dnd5eAbility::Strength,

			Self::AnimalHandling
			| Self::Insight
			| Self::Medicine
			| Self::Perception
			| Self::Survival => Dnd5eAbility::Wisdom,
		}
	}
}
