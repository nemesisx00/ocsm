use serde::{Deserialize, Serialize};

use crate::data::dice::Dnd5eDie;
use crate::data::features::Dnd5eFeature;
use super::{Dnd5eClassLevel, Dnd5eClassName, Dnd5eMulticlassRequirements};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eClass
{
	pub class: Dnd5eClassName,
	pub currentLevel: u8,
	pub description: String,
	pub hitDie: Dnd5eDie,
	pub levels: Vec<Dnd5eClassLevel>,
	pub multiclassRequirements: Dnd5eMulticlassRequirements,
	pub usedHitDice: u8,
}

impl Dnd5eClass
{
	/// Get the complete list of class features available based on the current class level.
	pub fn features(&self) -> Vec<Dnd5eFeature>
	{
		return self.levels.iter()
			.filter(|cl| cl.level <= self.currentLevel)
			.cloned()
			.map(|cl| cl.features)
			.flatten()
			.collect()
	}
	
	pub fn remainingHitDice(&self) -> u8
	{
		return match self.usedHitDice > self.currentLevel
		{
			false => self.currentLevel - self.usedHitDice,
			true => 0,
		}
	}
}
