use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::attributes::CofdAttributes;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CofdAttributesPhysical
{
	pub dexterity: u64,
	pub stamina: u64,
	pub strength: u64,
}

impl Default for CofdAttributesPhysical
{
	fn default() -> Self
	{
		return Self
		{
			dexterity: 1,
			stamina: 1,
			strength: 1,
		};
	}
}

impl From<CofdAttributes> for CofdAttributesPhysical
{
	fn from(value: CofdAttributes) -> Self
	{
		return Self
		{
			dexterity: value.dexterity,
			stamina: value.stamina,
			strength: value.strength,
		};
	}
}

impl RadioChannel<CofdAttributesPhysical> for GameSystem {}
