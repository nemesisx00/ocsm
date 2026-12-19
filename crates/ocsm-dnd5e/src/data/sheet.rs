use data::traits::CharacterSheet;
use serde::{Deserialize, Serialize};

use crate::data::class::Dnd5eClass;
use crate::data::features::Dnd5eFeatureEffect;

use super::abilities::Dnd5eAbilities;
use super::skills::Dnd5eSkills;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eSheet
{
	pub alignment: String,
	pub attributes: Dnd5eAbilities,
	pub bonds: Vec<String>,
	pub classes: Vec<Dnd5eClass>,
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
		
		// Account for any armor class modifiers in class features
		for class in self.classes.iter()
		{
			for feature in class.features()
			{
				for value in feature.effects.iter()
					.filter_map(|fe| match fe
					{
						Dnd5eFeatureEffect::ArmorClass(value) => Some(value),
						_ => None,
					})
				{
					ac += value;
				}
			}
		}
		
		return ac as u8;
	}
	
	pub fn calculateProficiencyBonus(&self) -> u8
	{
		return match self.characterLevel()
		{
			0..=4 => 2,
			5..=8 => 3,
			9..=12 => 4,
			13..=16 => 5,
			_ => 6
		}
	}
	
	pub fn characterLevel(&self) -> u8
	{
		return self.classes.iter()
			.fold(0, |acc, c| acc + c.currentLevel)
	}
}
