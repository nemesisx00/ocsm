use cofd::data::{CofdAttributes, CofdSkills, Inventory, Merit, Specialty};
use data::stateful::StatefulValue;
use data::traits::CharacterSheet;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

use super::{FeedingTarget, CruacRite, CustomDiscipline, Devotion,
	Discipline, DisciplineNames, ThebanMiracle};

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
	pub customDisciplines: Vec<CustomDiscipline>,
	pub devotions: Vec<Devotion>,
	pub dirge: String,
	pub disciplines: Vec<Discipline>,
	pub experience: u64,
	pub mask: String,
	pub merits: Vec<Merit>,
	pub miracles: Vec<ThebanMiracle>,
	pub health: StatefulValue,
	pub humanity: u64,
	pub inventory: Inventory,
	pub name: String,
	pub player: String,
	pub rites: Vec<CruacRite>,
	pub size: u64,
	pub skills: CofdSkills,
	pub specialties: Vec<Specialty>,
	pub vitae: u64,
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
			customDisciplines: Default::default(),
			devotions: Default::default(),
			dirge: Default::default(),
			disciplines: Default::default(),
			experience: Default::default(),
			health: Default::default(),
			humanity: 7,
			inventory: Default::default(),
			mask: Default::default(),
			merits: Default::default(),
			miracles: Default::default(),
			name: Default::default(),
			player: Default::default(),
			rites: Default::default(),
			size: 5,
			skills: Default::default(),
			specialties: Default::default(),
			vitae: Default::default(),
			willpower: Default::default(),
		};
	}
}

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
				.find(|d| d.name == DisciplineNames::Celerity)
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
				.find(|d| d.name == DisciplineNames::Resilience)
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
		for name in DisciplineNames::iter()
		{
			if let Some(d) = self.disciplines.iter()
				.find(|d| d.name == name)
				.cloned()
			{
				disciplines.push(d);
			}
		}
		
		self.disciplines = disciplines;
	}
}
