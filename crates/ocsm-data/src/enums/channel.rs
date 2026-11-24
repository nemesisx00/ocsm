use freya::radio::RadioChannel;

use super::ActiveContent;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DataChannel
{
	ActiveContent,
}

impl RadioChannel<ActiveContent> for DataChannel {}
