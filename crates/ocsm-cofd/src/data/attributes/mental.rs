use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::attributes::CofdAttributes;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CofdAttributesMental
{
	pub intelligence: u64,
	pub resolve: u64,
	pub wits: u64,
}

impl Default for CofdAttributesMental
{
	fn default() -> Self
	{
		return Self
		{
			intelligence: 1,
			resolve: 1,
			wits: 1,
		};
	}
}

impl From<CofdAttributes> for CofdAttributesMental
{
	fn from(value: CofdAttributes) -> Self
	{
		return Self
		{
			intelligence: value.intelligence,
			resolve: value.resolve,
			wits: value.wits,
		};
	}
}

impl RadioChannel<CofdAttributesMental> for GameSystem {}
