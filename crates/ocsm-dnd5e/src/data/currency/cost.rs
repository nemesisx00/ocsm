use serde::{Deserialize, Serialize};

use super::Dnd5eCurrency;

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub struct Dnd5eCost
{
	pub currency: Dnd5eCurrency,
	pub value: u32,
}
