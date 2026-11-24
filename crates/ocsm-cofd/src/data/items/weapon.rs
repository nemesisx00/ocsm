use std::cmp::Ordering;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Ord, Serialize)]
pub struct Weapon
{
	pub clip: String,
	pub damage: String,
	pub initiative: String,
	pub name: String,
	pub range: String,
	pub size: String,
	pub strength: String,
}

impl PartialOrd for Weapon
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return self.name.partial_cmp(&other.name);
	}
}

impl Weapon
{
	pub fn update(&mut self, other: &Weapon)
	{
		self.clip = other.clip.clone();
		self.damage = other.damage.clone();
		self.initiative = other.initiative.clone();
		self.name = other.name.clone();
		self.range = other.range.clone();
		self.size = other.size.clone();
		self.strength = other.strength.clone();
	}
}
