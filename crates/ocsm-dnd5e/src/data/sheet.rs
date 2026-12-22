use data::traits::CharacterSheet;
use itertools::Itertools;
use serde::{Deserialize, Serialize};

use super::Dnd5eTraitEffect;
use super::abilities::Dnd5eAbilities;
use super::class::Dnd5eClass;
use super::items::{Dnd5eItem, Dnd5eItemType};
use super::purse::Dnd5eCoinPurse;
use super::skills::Dnd5eSkills;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eSheet
{
	pub abilities: Dnd5eAbilities,
	pub armorClassOverride: Option<u8>,
	pub alignment: String,
	pub bonds: Vec<String>,
	pub classes: Vec<Dnd5eClass>,
	pub coinPurse: Dnd5eCoinPurse,
	pub deathSaveFailures: u8,
	pub deathSaveSuccesses: u8,
	pub flaws: Vec<String>,
	pub hitPointsCurrent: u16,
	pub hitPointsMax: u16,
	pub hitPointsTemporary: u16,
	pub ideals: Vec<String>,
	pub inventory: Vec<Dnd5eItem>,
	pub name: String,
	pub personalityTraits: Vec<String>,
	pub player: String,
	pub speed: u16,
	pub skills: Dnd5eSkills,
}

impl CharacterSheet for Dnd5eSheet {}

impl Dnd5eSheet
{
	pub const BaseArmorClass: i8 = 10;
	pub const BaseDexterityLimit: i8 = 15;
	
	/// Calculates the correct armor class for the character.
	/// 
	/// Factors in ability scores, class features, equipped armor with its
	/// dexterity modifier limit, and other items that increase armor class.
	/// Items must be equipped and attuned, if they require attunement.
	/// 
	/// If `armorClassOverride` is `Some`, returns that value instead of
	/// calculating anything.
	pub fn calculateArmorClass(&self) -> u8
	{
		if let Some(ac) = self.armorClassOverride
		{
			return ac;
		}
		
		let mut ac = Self::BaseArmorClass;
		let mut dexLimit = Self::BaseDexterityLimit;

		// Account for currently equipped armor
		if let Some(armor) = self.inventory.iter()
			.cloned()
			.sorted()
			.find(|i| i.itemType == Dnd5eItemType::Armor && i.equipped)
		{
			for (value, limit) in armor.effects.iter()
				.filter_map(|fe| match fe
				{
					Dnd5eTraitEffect::ArmorClass(value, limit) => Some((value, limit)),
					_ => None,
				})
			{
				ac = *value;
				if let Some(limit) = limit
				{
					dexLimit = *limit;
				};
			}
		}
		
		ac += match dexLimit >= self.abilities.dexterity.modifier()
		{
			false => dexLimit,
			true => self.abilities.dexterity.modifier(),
		};
		
		// Account for any armor class modifiers in class features
		for class in self.classes.iter()
		{
			for feature in class.features()
			{
				for value in feature.effects.iter()
					.filter_map(|fe| match fe
					{
						Dnd5eTraitEffect::ArmorClass(value, _) => Some(value),
						_ => None,
					})
				{
					ac += value;
				}
			}
		}
		
		// Other equipped non-armor items that modify AC
		for item in self.inventory.iter()
			.filter(|i|
				i.itemType != Dnd5eItemType::Armor
				&& i.equipped
				&& (!i.requiresAttunement || i.attuned)
			)
		{
			for value in item.effects.iter()
				.filter_map(|fe| match fe
				{
					Dnd5eTraitEffect::ArmorClass(value, _) => Some(value),
					_ => None,
				})
			{
				ac += *value;
			}
		}
		
		// Just in case, since this needs to convert to u8
		if ac < 0
		{
			ac = 0;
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

#[cfg(test)]
mod tests
{
	use super::*;
	
	#[test]
	fn armorClass()
	{
		let mut sheet = Dnd5eSheet::default();
		sheet.abilities.dexterity.value = 13;
		
		sheet.inventory.push(Dnd5eItem
		{
			effects: vec![
				Dnd5eTraitEffect::ArmorClass(14, Some(2)),
			],
			equipable: true,
			equipped: true,
			itemType: Dnd5eItemType::Armor,
			name: "Breastplate".into(),
			..Default::default()
		});
		
		sheet.inventory.push(Dnd5eItem
		{
			effects: vec![
				Dnd5eTraitEffect::ArmorClass(11, None),
			],
			equipable: true,
			equipped: false,
			itemType: Dnd5eItemType::Armor,
			name: "Leather Armor".into(),
			..Default::default()
		});

		let expected = 15;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);

		sheet.inventory.iter_mut().for_each(|i| i.equipped = false);
		let expected = 11;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);

		sheet.inventory.iter_mut().for_each(|i| i.equipped = true);
		let expected = 12;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);
		
		sheet.inventory.push(Dnd5eItem
		{
			effects: vec![
				Dnd5eTraitEffect::ArmorClass(2, None),
			],
			equipable: true,
			equipped: true,
			itemType: Dnd5eItemType::Shield,
			name: "Shield".into(),
			..Default::default()
		});
		
		sheet.inventory.push(Dnd5eItem
		{
			attuned: false,
			effects: vec![
				Dnd5eTraitEffect::ArmorClass(1, None),
			],
			equipable: true,
			equipped: true,
			itemType: Dnd5eItemType::Item,
			name: "Ring of Protection".into(),
			requiresAttunement: true,
			..Default::default()
		});
		
		let expected = 14;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);

		if let Some(ring) = sheet.inventory.iter_mut()
			.find(|i| &i.name == "Ring of Protection")
		{
			ring.attuned = true;
		}
		
		let expected = 15;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);
		
		sheet.inventory.push(Dnd5eItem
		{
			effects: vec![
				Dnd5eTraitEffect::ArmorClass(-127, None),
			],
			equipable: true,
			equipped: true,
			itemType: Dnd5eItemType::Item,
			name: "Ring of Vulnerability".into(),
			..Default::default()
		});
		
		let expected = 0;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);
		
		sheet.armorClassOverride = Some(27);
		let expected = 27;
		let result = sheet.calculateArmorClass();
		assert_eq!(expected, result);
	}
}
