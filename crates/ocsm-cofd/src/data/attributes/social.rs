use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::attributes::CofdAttributes;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CofdAttributesSocial
{
	pub composure: u64,
	pub presence: u64,
	pub manipulation: u64,
}

impl Default for CofdAttributesSocial
{
	fn default() -> Self
	{
		return Self
		{
			composure: 1,
			manipulation: 1,
			presence: 1,
		};
	}
}

impl From<CofdAttributes> for CofdAttributesSocial
{
	fn from(value: CofdAttributes) -> Self
	{
		return Self
		{
			composure: value.composure,
			presence: value.presence,
			manipulation: value.manipulation,
		};
	}
}

impl RadioChannel<CofdAttributesSocial> for GameSystem {}
