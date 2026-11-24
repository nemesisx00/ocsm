use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::mental::CofdAttributesMental;
use super::physical::CofdAttributesPhysical;
use super::social::CofdAttributesSocial;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CofdAttributes
{
	pub composure: u64,
	pub dexterity: u64,
	pub intelligence: u64,
	pub manipulation: u64,
	pub presence: u64,
	pub resolve: u64,
	pub stamina: u64,
	pub strength: u64,
	pub wits: u64,
}

impl Default for CofdAttributes
{
	fn default() -> Self
	{
		return Self
		{
			composure: 1,
			dexterity: 1,
			intelligence: 1,
			manipulation: 1,
			presence: 1,
			resolve: 1,
			stamina: 1,
			strength: 1,
			wits: 1,
		};
	}
}

impl From<CofdAttributesMental> for CofdAttributes
{
	fn from(value: CofdAttributesMental) -> Self
	{
		return Self
		{
			intelligence: value.intelligence,
			resolve: value.resolve,
			wits: value.wits,
			..Default::default()
		};
	}
}

impl From<CofdAttributesPhysical> for CofdAttributes
{
	fn from(value: CofdAttributesPhysical) -> Self
	{
		return Self
		{
			dexterity: value.dexterity,
			stamina: value.stamina,
			strength: value.strength,
			..Default::default()
		};
	}
}

impl From<CofdAttributesSocial> for CofdAttributes
{
	fn from(value: CofdAttributesSocial) -> Self
	{
		return Self
		{
			composure: value.composure,
			manipulation: value.manipulation,
			presence: value.presence,
			..Default::default()
		};
	}
}

impl RadioChannel<CofdAttributes> for GameSystem {}

impl CofdAttributes
{
	pub fn updateMental(&mut self, mental: CofdAttributesMental)
	{
		self.intelligence = mental.intelligence;
		self.resolve = mental.resolve;
		self.wits = mental.wits;
	}
	
	pub fn updatePhysical(&mut self, physical: CofdAttributesPhysical)
	{
		self.dexterity = physical.dexterity;
		self.stamina = physical.stamina;
		self.strength = physical.strength;
	}
	
	pub fn updateSocial(&mut self, social: CofdAttributesSocial)
	{
		self.composure = social.composure;
		self.manipulation = social.manipulation;
		self.presence = social.presence;
	}
}
