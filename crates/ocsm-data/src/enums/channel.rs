use freya::radio::RadioChannel;

use crate::config::AppConfig;
use crate::state::AppState;
use crate::traits::MetadataContainer;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DataChannel
{
	AppConfig,
	AppState,
	Metadata,
}

impl RadioChannel<AppConfig> for DataChannel {}
impl RadioChannel<AppState> for DataChannel {}
impl<T: MetadataContainer> RadioChannel<T> for DataChannel {}
