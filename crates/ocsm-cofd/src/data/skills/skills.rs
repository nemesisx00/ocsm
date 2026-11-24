use data::game::GameSystem;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use super::CofdSkillsMental;
use super::CofdSkillsPhysical;
use super::CofdSkillsSocial;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CofdSkills
{
	pub academics: u64,
	pub animalKen: u64,
	pub athletics: u64,
	pub brawl: u64,
	pub computer: u64,
	pub crafts: u64,
	pub drive: u64,
	pub empathy: u64,
	pub expression: u64,
	pub firearms: u64,
	pub intimidation: u64,
	pub investigation: u64,
	pub larceny: u64,
	pub medicine: u64,
	pub occult: u64,
	pub persuasion: u64,
	pub politics: u64,
	pub science: u64,
	pub socialize: u64,
	pub stealth: u64,
	pub streetwise: u64,
	pub subterfuge: u64,
	pub survival: u64,
	pub weaponry: u64,
}

impl From<CofdSkillsMental> for CofdSkills
{
	fn from(value: CofdSkillsMental) -> Self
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
			..Default::default()
		};
	}
}

impl From<CofdSkillsPhysical> for CofdSkills
{
	fn from(value: CofdSkillsPhysical) -> Self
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
			..Default::default()
		};
	}
}

impl From<CofdSkillsSocial> for CofdSkills
{
	fn from(value: CofdSkillsSocial) -> Self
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
			..Default::default()
		};
	}
}

impl RadioChannel<CofdSkills> for GameSystem {}

impl CofdSkills
{
	pub fn updateMental(&mut self, value: CofdSkillsMental)
	{
		self.academics = value.academics;
		self.computer = value.computer;
		self.crafts = value.crafts;
		self.investigation = value.investigation;
		self.medicine = value.medicine;
		self.occult = value.occult;
		self.politics = value.politics;
		self.science = value.science;
	}
	
	pub fn updatePhysical(&mut self, value: CofdSkillsPhysical)
	{
		self.athletics = value.athletics;
		self.brawl = value.brawl;
		self.drive = value.drive;
		self.firearms = value.firearms;
		self.larceny = value.larceny;
		self.stealth = value.stealth;
		self.survival = value.survival;
		self.weaponry = value.weaponry;
	}
	
	pub fn updateSocial(&mut self, value: CofdSkillsSocial)
	{
		self.animalKen = value.animalKen;
		self.empathy = value.empathy;
		self.expression = value.expression;
		self.intimidation = value.intimidation;
		self.persuasion = value.persuasion;
		self.socialize = value.socialize;
		self.streetwise = value.streetwise;
		self.subterfuge = value.subterfuge;
	}
}
