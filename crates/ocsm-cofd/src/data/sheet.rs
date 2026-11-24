use anyhow::Result;
use data::game::{GameSystem, SheetId};
use data::stateful::StatefulValue;
use data::traits::CharacterSheet;
use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use crate::data::attributes::CofdAttributes;
use crate::data::items::{Equipment, Weapon};
use crate::data::merit::Merit;
use crate::data::skills::{CofdSkills, Specialty};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CofdSheet
{
	pub id: SheetId,
	pub age: u64,
	pub armor: String,
	pub aspirations: Vec<String>,
	pub attributes: CofdAttributes,
	pub beats: u64,
	pub chronicle: String,
	pub concept: String,
	pub conditions: Vec<String>,
	pub equipment: Vec<Equipment>,
	pub experience: u64,
	pub faction: String,
	pub group: String,
	pub health: StatefulValue,
	pub integrity: u64,
	pub merits: Vec<Merit>,
	pub name: String,
	pub player: String,
	pub size: u64,
	pub skills: CofdSkills,
	pub specialties: Vec<Specialty>,
	pub vice: String,
	pub virtue: String,
	pub weapons: Vec<Weapon>,
	pub willpower: u64,
}

impl CharacterSheet for CofdSheet
{
	fn serialize(&self) -> Result<String>
	{
		return Ok(serde_json::to_string(self)?);
	}
	
	fn update(&mut self, other: &Self)
	{
		self.age = other.age;
		self.armor = other.armor.clone();
		self.aspirations = other.aspirations.clone();
		self.attributes = other.attributes;
		self.beats = other.beats;
		self.chronicle = other.chronicle.clone();
		self.concept = other.concept.clone();
		self.conditions = other.conditions.clone();
		self.equipment = other.equipment.clone();
		self.experience = other.experience;
		self.faction = other.faction.clone();
		self.group = other.group.clone();
		self.health = other.health;
		self.integrity = other.integrity;
		self.merits = other.merits.clone();
		self.name = other.name.clone();
		self.player = other.player.clone();
		self.size = other.size;
		self.skills = other.skills;
		self.specialties = other.specialties.clone();
		self.vice = other.vice.clone();
		self.virtue = other.virtue.clone();
		self.weapons = other.weapons.clone();
		self.willpower = other.willpower;
	}
}

impl Default for CofdSheet
{
	fn default() -> Self
	{
		return Self
		{
			id: GameSystem::Cofd.into(),
			age: Default::default(),
			armor: Default::default(),
			aspirations: Default::default(),
			attributes: Default::default(),
			beats: Default::default(),
			chronicle: Default::default(),
			concept: Default::default(),
			conditions: Default::default(),
			equipment: Default::default(),
			experience: Default::default(),
			faction: Default::default(),
			group: Default::default(),
			health: Default::default(),
			integrity: 7,
			merits: Default::default(),
			name: Default::default(),
			player: Default::default(),
			size: 5,
			skills: Default::default(),
			specialties: Default::default(),
			vice: Default::default(),
			virtue: Default::default(),
			weapons: Default::default(),
			willpower: Default::default(),
		};
	}
}

impl RadioChannel<CofdSheet> for GameSystem {}

impl CofdSheet
{
	pub const TraitMax: u64 = 5;
	
	pub fn calculateDefense(&self) -> u64
	{
		return self.skills.athletics
			+ match self.attributes.dexterity > self.attributes.wits
			{
				true => self.attributes.wits,
				false => self.attributes.dexterity,
			};
	}
	
	pub fn calculateInitiativeMod(&self) -> u64
	{
		return self.attributes.dexterity
			+ self.attributes.composure;
	}
	
	pub fn calculateMaxHealth(&self) -> u64
	{
		return self.size + self.attributes.stamina;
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
	
	pub fn traitMax(&self) -> u64
	{
		return Self::TraitMax;
	}
}
