use data::traits::CharacterSheet;
use serde::{Deserialize, Serialize};

use super::abilities::Dnd5eAbilities;
use super::skills::Dnd5eSkills;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eSheet
{
	pub alignment: String,
	pub attributes: Dnd5eAbilities,
	pub bonds: Vec<String>,
	pub deathSaveFailures: u8,
	pub deathSaveSuccesses: u8,
	pub flaws: Vec<String>,
	pub hitPointsCurrent: u16,
	pub hitPointsMax: u16,
	pub hitPointsTemporary: u16,
	pub ideals: Vec<String>,
	pub name: String,
	pub personalityTraits: Vec<String>,
	pub player: String,
	pub speed: u16,
	pub skills: Dnd5eSkills,
}

impl CharacterSheet for Dnd5eSheet {}

impl Dnd5eSheet
{
	pub const BaseArmorClass: u8 = 10;
	
	pub fn calculateArmorClass(&self) -> u8
	{
		let mut ac = Self::BaseArmorClass as i8;
		//TODO: account for equipped armor
		/*
		match armor
		{
			None => Self::BaseArmorClass as i8,
			Some(armor) => armor.ac,
		}
		*/
		ac += self.attributes.dexterity.modifier();
		return ac as u8;
	}

	pub fn calculateProficiencyBonus(&self) -> u8
	{
		//TODO: Based on total character level
		return 2;
	}
}
