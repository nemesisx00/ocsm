use serde::{Deserialize, Serialize};

use crate::data::abilities::Dnd5eAbility;
use crate::data::proficiency::Dnd5eProficiency;
use crate::data::skills::Dnd5eSkillName;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Dnd5eTraitEffect
{
	/// (AC, Dex Limit)
	/// 
	/// Only actual armor has a dexterity modifier limit.
	ArmorClass(i8, Option<i8>),
	
	AbilityScore(Dnd5eAbility, i8),
	HitPointsAdd(u16),
	Language(String),
	SavingThrow(Dnd5eAbility, Dnd5eProficiency),
	
	/// Combination skill modifier and/or proficiency.
	Skill(Dnd5eSkillName, Option<i8>, Option<Dnd5eProficiency>),
	
	Spell(String),//Dnd5eSpell
	Tool(String, Dnd5eProficiency),
}
