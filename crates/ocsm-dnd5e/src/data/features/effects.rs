use serde::{Deserialize, Serialize};

use crate::data::abilities::Dnd5eAbility;
use crate::data::proficiency::Dnd5eProficiency;
use crate::data::skills::Dnd5eSkillName;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum Dnd5eFeatureEffect
{
	#[default]
	None,
	ArmorClass(i8),
	AbilityScore(Dnd5eAbility, i8),
	HitPointsAdd(u16),
	Language(String),
	SavingThrow(Dnd5eAbility, Dnd5eProficiency),
	Skill(Dnd5eSkillName, Option<u8>, Option<Dnd5eProficiency>),
	Spell(String),//Dnd5eSpell
	Tool(String, Dnd5eProficiency),
}
