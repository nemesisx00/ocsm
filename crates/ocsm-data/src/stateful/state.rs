use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum StateValue
{
	CircleHalf,
	#[default]
	CircleOne,
	CircleRed,
	BoxOne,
	BoxTwo,
	BoxThree,
}
