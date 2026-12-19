use serde::{Deserialize, Serialize};

use crate::data::skills::Dnd5eSkillName;
use super::Dnd5eSkill;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eSkills
{
	pub acrobatics: Dnd5eSkill,
	pub animalHandling: Dnd5eSkill,
	pub arcana: Dnd5eSkill,
	pub athletics: Dnd5eSkill,
	pub deception: Dnd5eSkill,
	pub history: Dnd5eSkill,
	pub insight: Dnd5eSkill,
	pub intimidation: Dnd5eSkill,
	pub investigation: Dnd5eSkill,
	pub medicine: Dnd5eSkill,
	pub nature: Dnd5eSkill,
	pub perception: Dnd5eSkill,
	pub performance: Dnd5eSkill,
	pub persuasion: Dnd5eSkill,
	pub religion: Dnd5eSkill,
	pub sleightOfHand: Dnd5eSkill,
	pub stealth: Dnd5eSkill,
	pub survival: Dnd5eSkill,
}

impl Default for Dnd5eSkills
{
	fn default() -> Self
	{
		return Self
		{
			acrobatics: Dnd5eSkillName::Acrobatics.into(),
			animalHandling: Dnd5eSkillName::AnimalHandling.into(),
			arcana: Dnd5eSkillName::Arcana.into(),
			athletics: Dnd5eSkillName::Athletics.into(),
			deception: Dnd5eSkillName::Deception.into(),
			history: Dnd5eSkillName::History.into(),
			insight: Dnd5eSkillName::Insight.into(),
			intimidation: Dnd5eSkillName::Intimidation.into(),
			investigation: Dnd5eSkillName::Investigation.into(),
			medicine: Dnd5eSkillName::Medicine.into(),
			nature: Dnd5eSkillName::Nature.into(),
			perception: Dnd5eSkillName::Perception.into(),
			performance: Dnd5eSkillName::Performance.into(),
			persuasion: Dnd5eSkillName::Persuasion.into(),
			religion: Dnd5eSkillName::Religion.into(),
			sleightOfHand: Dnd5eSkillName::SleightOfHand.into(),
			stealth: Dnd5eSkillName::Stealth.into(),
			survival: Dnd5eSkillName::Survival.into(),
		}
	}
}
