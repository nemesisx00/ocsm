use std::collections::HashMap;

use cofd::data::CofdAction;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Devotion
{
	pub action: CofdAction,
	pub cost: String,
	pub description: String,
	pub dicePool: String,
	pub disciplines: HashMap<String, u64>,
	pub name: String,
	pub result: String,
}
