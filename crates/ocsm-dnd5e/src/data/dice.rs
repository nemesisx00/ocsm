use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum Dnd5eDie
{
	D4,
	D6,
	D8,
	D10,
	D12,
	#[default]
	D20,
	D100,
}

impl Dnd5eDie
{
	pub fn dice(&self, quantity: impl Into<u8>) -> String
	{
		return format!("{}{}", quantity.into(), self.sides().to_ascii_lowercase());
	}
	
	pub fn sides(&self) -> u8
	{
		return match self
		{
			Self::D4 => 4,
			Self::D6 => 6,
			Self::D8 => 8,
			Self::D10 => 10,
			Self::D12 => 12,
			Self::D20 => 20,
			Self::D100 => 100,
		}
	}
}
