use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::skills::CofdSkills;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CofdSkillsMental
{
	pub academics: u64,
	pub computer: u64,
	pub crafts: u64,
	pub investigation: u64,
	pub medicine: u64,
	pub occult: u64,
	pub politics: u64,
	pub science: u64,
}

impl From<CofdSkills> for CofdSkillsMental
{
	fn from(value: CofdSkills) -> Self
	{
		return Self
		{
			academics: value.academics,
			computer: value.computer,
			crafts: value.crafts,
			investigation: value.investigation,
			medicine: value.medicine,
			occult: value.occult,
			politics: value.politics,
			science: value.science,
		};
	}
}

impl RadioChannel<CofdSkillsMental> for GameSystem {}
