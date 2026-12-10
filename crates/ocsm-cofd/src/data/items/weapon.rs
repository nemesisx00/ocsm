use std::cmp::Ordering;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Ord, Serialize)]
pub struct Weapon
{
	pub clip: String,
	pub damage: u64,
	pub initiative: i64,
	pub name: String,
	pub range: String,
	pub size: u64,
	pub strength: u64,
}

impl PartialOrd for Weapon
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return self.name.partial_cmp(&other.name);
	}
}

impl ToString for Weapon
{
	fn to_string(&self) -> String
	{
		return self.name.clone();
	}
}

impl Weapon
{
	pub fn update(&mut self, other: &Weapon)
	{
		self.clip = other.clip.clone();
		self.damage = other.damage;
		self.initiative = other.initiative;
		self.name = other.name.clone();
		self.range = other.range.clone();
		self.size = other.size;
		self.strength = other.strength;
	}
}
