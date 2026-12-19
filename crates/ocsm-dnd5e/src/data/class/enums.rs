use serde::{Deserialize, Serialize};
use strum_macros::AsRefStr;

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, PartialEq, PartialOrd, Serialize)]
pub enum Dnd5eClassName
{
	#[default]
	Barbarian,
	Bard,
	Cleric,
	Druid,
	Fighter,
	Monk,
	Paladin,
	Ranger,
	Rogue,
	Sorcerer,
	Warlock,
	Wizard,
}
