use std::cmp::Ordering;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Ord, Serialize)]
pub struct Equipment
{
	pub cost: u64,
	pub durability: u64,
	pub name: String,
	pub size: u64,
	pub structure: u64,
}

impl PartialOrd for Equipment
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return self.name.partial_cmp(&other.name);
	}
}

impl ToString for Equipment
{
	fn to_string(&self) -> String
	{
		return self.name.clone();
	}
}

impl Equipment
{
	pub fn update(&mut self, other: &Self)
	{
		self.cost = other.cost.clone();
		self.durability = other.durability.clone();
		self.name = other.name.clone();
		self.size = other.size.clone();
		self.structure = other.structure.clone();
	}
}
