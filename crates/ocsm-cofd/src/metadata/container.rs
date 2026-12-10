use data::enums::DataChannel;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};

use crate::data::{Equipment, Merit, Vehicle, Weapon};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct MetadataContainer
{
	pub equipment: Vec<Equipment>,
	pub merits: Vec<Merit>,
	pub vehicles: Vec<Vehicle>,
	pub weapons: Vec<Weapon>,
}

impl RadioChannel<MetadataContainer> for DataChannel {}

impl MetadataContainer
{
	pub const FileName: &str = "cofd-metadata.json";

	pub fn removeMerit(&mut self, merit: &Merit)
	{
		let found = self.merits.iter()
			.cloned()
			.enumerate()
			.find(|(_, m)| m == merit);
		
		if let Some((i, _)) = found
		{
			self.merits.remove(i);
		}
	}
}
