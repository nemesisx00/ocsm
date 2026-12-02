use serde::{Deserialize, Serialize};

use super::{Equipment, Weapon, Vehicle};

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub struct Inventory
{
	pub equipment: Vec<Equipment>,
	pub miscellaneous: Vec<String>,
	pub vehicles: Vec<Vehicle>,
	pub weapons: Vec<Weapon>,
}
