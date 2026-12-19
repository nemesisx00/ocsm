use serde::{Deserialize, Serialize};

use crate::data::abilities::{Dnd5eAbilityScore, Dnd5eAbility};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eAbilities
{
	pub charisma: Dnd5eAbilityScore,
	pub dexterity: Dnd5eAbilityScore,
	pub constitution: Dnd5eAbilityScore,
	pub intelligence: Dnd5eAbilityScore,
	pub strength: Dnd5eAbilityScore,
	pub wisdom: Dnd5eAbilityScore,
}

impl Default for Dnd5eAbilities
{
	fn default() -> Self
	{
		return Self
		{
			charisma: Dnd5eAbility::Charisma.into(),
			constitution: Dnd5eAbility::Constitution.into(),
			dexterity: Dnd5eAbility::Dexterity.into(),
			intelligence: Dnd5eAbility::Intelligence.into(),
			strength: Dnd5eAbility::Strength.into(),
			wisdom: Dnd5eAbility::Wisdom.into(),
		}
	}
}
