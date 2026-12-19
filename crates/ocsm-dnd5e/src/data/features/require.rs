use serde::{Deserialize, Serialize};

use crate::data::class::Dnd5eClassName;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, PartialOrd, Serialize)]
pub enum Dnd5eFeatureRequirement
{
	#[default]
	None,
	CharacterLevel(u8),
	ClassLevel(Dnd5eClassName, u8),
}
