use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::skills::CofdSkills;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CofdSkillsPhysical
{
	pub athletics: u64,
	pub brawl: u64,
	pub drive: u64,
	pub firearms: u64,
	pub larceny: u64,
	pub stealth: u64,
	pub survival: u64,
	pub weaponry: u64,
}

impl From<CofdSkills> for CofdSkillsPhysical
{
	fn from(value: CofdSkills) -> Self
	{
		return Self
		{
			athletics: value.athletics,
			brawl: value.brawl,
			drive: value.drive,
			firearms: value.firearms,
			larceny: value.larceny,
			stealth: value.stealth,
			survival: value.survival,
			weaponry: value.weaponry,
		};
	}
}

impl RadioChannel<CofdSkillsPhysical> for GameSystem {}
