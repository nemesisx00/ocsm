use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, EnumIter};

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, EnumIter, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum CofdAction
{
	#[default]
	None,
	Instant,
	Reflexive,
	Extended,
	Contested,
}
