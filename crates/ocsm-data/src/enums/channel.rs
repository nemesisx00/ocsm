use freya::radio::RadioChannel;

use crate::config::AppConfig;
use crate::state::AppState;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DataChannel
{
	AppConfig,
	AppState,
	Metadata,
}

impl RadioChannel<AppConfig> for DataChannel {}
impl RadioChannel<AppState> for DataChannel {}
