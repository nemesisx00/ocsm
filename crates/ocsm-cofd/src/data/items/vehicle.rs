use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub struct Vehicle
{
	pub diceModifier: i64,
	pub durability: u64,
	pub name: String,
	pub size: u64,
	pub speed: u64,
	pub structure: u64,
}

impl ToString for Vehicle
{
	fn to_string(&self) -> String
	{
		return self.name.clone();
	}
}
