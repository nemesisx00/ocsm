use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::data::Dnd5eTraitEffect;

use super::Dnd5eFeatureRequirement;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eFeature
{
	pub name: String,
	pub description: String,
	pub effects: Vec<Dnd5eTraitEffect>,
	pub requirements: Vec<Dnd5eFeatureRequirement>,
}

impl PartialOrd for Dnd5eFeature
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return match self.requirements.partial_cmp(&other.requirements)
		{
			None => self.name.partial_cmp(&other.name),
			Some(result) => match result
			{
				Ordering::Equal => self.name.partial_cmp(&other.name),
				_ => Some(result)
			}
		}
	}
}
