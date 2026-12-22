use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::data::Dnd5eTraitEffect;
use crate::data::currency::Dnd5eCost;

use super::Dnd5eItemType;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Ord, Serialize)]
pub struct Dnd5eItem
{
	pub attuned: bool,
	pub cost: Vec<Dnd5eCost>,
	pub effects: Vec<Dnd5eTraitEffect>,
	pub equipable: bool,
	pub equipped: bool,
	pub itemType: Dnd5eItemType,
	pub name: String,
	pub requiresAttunement: bool,
	pub weight: i16,
}

impl PartialOrd for Dnd5eItem
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return match self.itemType.partial_cmp(&other.itemType)
		{
			None => None,
			Some(result) => match result
			{
				Ordering::Equal => match self.itemType.partial_cmp(&other.itemType)
				{
					None => Some(result),
					Some(result2) => match result2
					{
						Ordering::Equal => match self.itemType
						{
							Dnd5eItemType::Armor => match other.itemType
							{
								Dnd5eItemType::Armor => match self.effects.partial_cmp(&other.effects)
								{
									None => Some(result2),
									Some(result3) => match result3
									{
										Ordering::Equal => self.name.partial_cmp(&other.name),
										_ => Some(result3),
									}
								},
								
								_ => self.name.partial_cmp(&other.name),
							}
							
							_ => self.name.partial_cmp(&other.name),
						}
						
						_ => Some(result2),
					}
				}
				
				_ => Some(result),
			}
		};
	}
}
