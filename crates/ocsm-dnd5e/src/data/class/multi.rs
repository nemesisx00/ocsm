use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::data::abilities::Dnd5eAbility;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eMulticlassRequirements
{
	pub and: bool,
	pub abilityScores: HashMap<Dnd5eAbility, u8>,
}
