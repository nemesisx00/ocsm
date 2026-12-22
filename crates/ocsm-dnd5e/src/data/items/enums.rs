use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Dnd5eItemType
{
	Consumable,
	Weapon,
	Shield,
	Armor,
	Tool,
	#[default]
	Item,
}
