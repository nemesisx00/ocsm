use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum StatefulMode
{
	#[default]
	CircleOne,
	CircleThree,
	BoxOne,
	BoxTwo,
	BoxThree,
}

impl StatefulMode
{
	pub fn maxStates(mode: Self) -> u32
	{
		return match mode
		{
			Self::CircleOne => 2,
			Self::CircleThree => 4,
			Self::BoxOne => 2,
			Self::BoxTwo => 3,
			Self::BoxThree => 4,
		};
	}
}
