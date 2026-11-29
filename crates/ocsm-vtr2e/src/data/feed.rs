use strum_macros::AsRefStr;

#[derive(AsRefStr, Clone, Copy, Debug, Default, Eq, PartialEq, PartialOrd, Ord)]
pub enum FeedingTarget
{
	#[default]
	Animals,
	Humans,
	Kindred,
}
