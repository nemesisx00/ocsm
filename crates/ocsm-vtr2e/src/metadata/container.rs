use cofd::data::{Equipment, Merit, Vehicle, Weapon};
use data::traits::MetadataContainer;
use serde::{Deserialize, Serialize};

use crate::data::{CruacRite, CustomDiscipline, Devotion, ThebanMiracle};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Vtr2eMetadata
{
	pub cruacRites: Vec<CruacRite>,
	pub devotions: Vec<Devotion>,
	pub disciplines: Vec<CustomDiscipline>,
	pub equipment: Vec<Equipment>,
	pub merits: Vec<Merit>,
	pub thebanMiracles: Vec<ThebanMiracle>,
	pub vehicles: Vec<Vehicle>,
	pub weapons: Vec<Weapon>,
}

impl MetadataContainer for Vtr2eMetadata {}

impl Vtr2eMetadata
{
	pub const FileName: &str = "vtr2e-metadata.json";
}
