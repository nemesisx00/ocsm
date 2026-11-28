use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumIter, EnumString};

use crate::game::GameSystem;

#[derive(Clone, Copy, Default, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, PartialEq, PartialOrd, Serialize)]
pub enum ActiveContent
{
	Game(GameSystem),
	#[default]
	Home,
	Config,
}

impl From<GameSystem> for ActiveContent
{
	fn from(value: GameSystem) -> Self
	{
    	return ActiveContent::Game(value);
	}
}
