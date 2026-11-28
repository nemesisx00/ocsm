use freya::radio::RadioChannel;

use crate::state::AppState;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DataChannel
{
	AppState,
}

impl RadioChannel<AppState> for DataChannel {}
