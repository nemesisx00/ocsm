use serde::{Deserialize, Serialize};

use crate::data::features::Dnd5eFeature;
use super::Dnd5eClassName;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eClassLevel
{
	pub class: Dnd5eClassName,
	pub features: Vec<Dnd5eFeature>,
	pub level: u8,
}
