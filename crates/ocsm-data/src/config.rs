use serde::{Deserialize, Serialize};

pub const AppConfigFileName: &str = "appConfig.json";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AppConfig
{
	pub maxRecentSheets: usize,
}

impl Default for AppConfig
{
	fn default() -> Self
	{
		return Self
		{	
			maxRecentSheets: 10,
		};
	}
}
