use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub enum CofdAttributeNames
{
	#[default]
	Composure,
	Dexterity,
	Intelligence,
	Manipulation,
	Presence,
	Resolve,
	Stamina,
	Strength,
	Wits,
}
