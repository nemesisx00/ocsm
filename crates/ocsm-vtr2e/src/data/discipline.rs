use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, EnumIter};

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, EnumIter, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Vtr2eDisciplineNames
{
	Animalism,
	Auspex,
	Celerity,
	Dominate,
	Majesty,
	Nightmare,
	Obfuscate,
	Protean,
	Resilience,
	Vigor,
	
	// Including the covenant blood sorceries here, since they function like Disciplines
	#[strum(to_string = "Coils of the Dragon")]
	CoilsOfTheDragon,
	
	#[serde(alias = "Cruac")]
	Crúac,
	
	#[strum(to_string = "Theban Sorcery")]
	ThebanSorcery,
	
	#[default]
	Custom,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Vtr2eDiscipline
{
	pub description: String,
	pub name: Vtr2eDisciplineNames,
	pub value: u64,
}

impl PartialOrd for Vtr2eDiscipline
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return match self.name.partial_cmp(&other.name)
		{
			None => self.value.partial_cmp(&other.value),
			
			Some(order) => match order
			{
				Ordering::Equal => self.value.partial_cmp(&other.value),
				_ => Some(order),
			}
		}
	}
}

impl Vtr2eDiscipline
{
	pub fn new(name: impl Into<Vtr2eDisciplineNames>) -> Self
	{
		return Self
		{
			name: name.into(),
			..Default::default()
		};
	}
}
