use cofd::data::{CofdAttributes, CofdSkills, Equipment, Merit, Specialty,
	Weapon};
use data::game::GameSystem;
use data::stateful::StatefulValue;
use data::traits::CharacterSheet;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use crate::data::{Vtr2eDiscipline, discipline::Vtr2eDisciplineNames};

use super::FeedingTarget;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Vtr2eSheet
{
	pub age: u64,
	pub apparentAge: u64,
	pub armor: String,
	pub aspirations: Vec<String>,
	pub attributes: CofdAttributes,
	pub banes: Vec<String>,
	pub beats: u64,
	pub bloodline: String,
	pub bloodPotency: u64,
	pub chronicle: String,
	pub clan: String,
	pub concept: String,
	pub conditions: Vec<String>,
	pub covenant: String,
	pub dirge: String,
	pub disciplines: Vec<Vtr2eDiscipline>,
	pub equipment: Vec<Equipment>,
	pub experience: u64,
	pub mask: String,
	pub health: StatefulValue,
	pub humanity: u64,
	pub merits: Vec<Merit>,
	pub name: String,
	pub player: String,
	pub size: u64,
	pub skills: CofdSkills,
	pub specialties: Vec<Specialty>,
	pub vitae: u64,
	pub weapons: Vec<Weapon>,
	pub willpower: u64,
}

impl CharacterSheet for Vtr2eSheet {}

impl Default for Vtr2eSheet
{
	fn default() -> Self
	{
		return Self
		{
			age: Default::default(),
			apparentAge: Default::default(),
			armor: Default::default(),
			aspirations: Default::default(),
			attributes: Default::default(),
			banes: Default::default(),
			beats: Default::default(),
			bloodPotency: 1,
			bloodline: Default::default(),
			chronicle: Default::default(),
			clan: Default::default(),
			concept: Default::default(),
			conditions: Default::default(),
			covenant: Default::default(),
			dirge: Default::default(),
			disciplines: Default::default(),
			equipment: Default::default(),
			experience: Default::default(),
			health: Default::default(),
			humanity: 7,
			mask: Default::default(),
			merits: Default::default(),
			name: Default::default(),
			player: Default::default(),
			size: 5,
			skills: Default::default(),
			specialties: Default::default(),
			vitae: Default::default(),
			weapons: Default::default(),
			willpower: Default::default(),
		};
	}
}

impl RadioChannel<Vtr2eSheet> for GameSystem {}

impl Vtr2eSheet
{
	pub fn calculateDefense(&self) -> u64
	{
		return self.skills.athletics
			+ match self.attributes.dexterity > self.attributes.wits
			{
				true => self.attributes.wits,
				false => self.attributes.dexterity,
			}
			+ self.disciplines.iter()
				.find(|d| d.name == Vtr2eDisciplineNames::Celerity)
				.map(|d| d.value)
				.unwrap_or_default();
	}
	
	pub fn calculateInitiativeMod(&self) -> u64
	{
		return self.attributes.dexterity + self.attributes.composure;
	}
	
	pub fn calculateMaxHealth(&self) -> u64
	{
		return self.size
			+ self.attributes.stamina
			+ self.disciplines.iter()
				.find(|d| d.name == Vtr2eDisciplineNames::Resilience)
				.map(|d| d.value)
				.unwrap_or_default();
	}
	
	pub fn calculateMaxWillpower(&self) -> u64
	{
		return self.attributes.resolve + self.attributes.composure;
	}
	
	pub fn calculateSpeed(&self) -> u64
	{
		return self.attributes.strength
			+ self.attributes.dexterity
			+ self.size;
	}
	
	pub fn validFeedingTargets(&self) -> FeedingTarget
	{
		return match self.bloodPotency
		{
			0..=2 => FeedingTarget::Animals,
			3..=5 => FeedingTarget::Humans,
			_ => FeedingTarget::Kindred,
		};
	}
	
	/// Calculates the maximum vitae and maximum vitae per turn.
	/// 
	/// Returns (max, maxPerTurn)
	pub fn maxVitae(&self) -> (u64, u64)
	{
		let max = match self.bloodPotency
		{
			0 => self.attributes.stamina,
			1 => 10,
			2 => 11,
			3 => 12,
			4 => 13,
			5 => 15,
			6 => 20,
			7 => 25,
			8 => 30,
			9 => 50,
			_ => 75,
		};
		
		let maxPerTurn = match self.bloodPotency
		{
			0..=1 => 1,
			2 => 2,
			3 => 3,
			4 => 4,
			5 => 5,
			6 => 6,
			7 => 7,
			8 => 8,
			9 => 10,
			_ => 15,
		};
		
		return (max, maxPerTurn);
	}
	
	pub fn traitMax(&self) -> u64
	{
		return match self.bloodPotency
		{
			0..=5 => 5,
			6 => 6,
			7 => 7,
			8 => 8,
			9 => 9,
			_ => 10,
		};
	}
	
	pub fn deduplicateDisciplines(&mut self)
	{
		let mut disciplines = vec![];
		
		// Only keep one instance for each "official" discipline
		for name in Vtr2eDisciplineNames::iter()
			.filter(|dn| dn != &Vtr2eDisciplineNames::Custom)
		{
			if let Some(d) = self.disciplines.iter()
				.find(|d| d.name == name)
				.cloned()
			{
				disciplines.push(d);
			}
		}
		
		// Keep all the custom disciplines
		for d in self.disciplines.iter()
			.filter(|d| d.name == Vtr2eDisciplineNames::Custom)
			.cloned()
		{
			disciplines.push(d);
		}
		
		self.disciplines = disciplines;
	}
}
