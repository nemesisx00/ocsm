use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::CofdSkills;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CofdSkillsSocial
{
	pub animalKen: u64,
	pub empathy: u64,
	pub expression: u64,
	pub intimidation: u64,
	pub persuasion: u64,
	pub socialize: u64,
	pub streetwise: u64,
	pub subterfuge: u64,
}

impl From<CofdSkills> for CofdSkillsSocial
{
	fn from(value: CofdSkills) -> Self
	{
		return Self
		{
			animalKen: value.animalKen,
			empathy: value.empathy,
			expression: value.expression,
			intimidation: value.intimidation,
			persuasion: value.persuasion,
			socialize: value.socialize,
			streetwise: value.streetwise,
			subterfuge: value.subterfuge,
		};
	}
}

impl RadioChannel<CofdSkillsSocial> for GameSystem {}
