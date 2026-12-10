use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CruacRite
{
	pub contested: Option<String>,
	pub description: String,
	pub name: String,
	pub level: u64,
	pub targetSuccesses: u64,
}

impl ToString for CruacRite
{
	fn to_string(&self) -> String
	{
		return self.name.clone();
	}
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ThebanMiracle
{
	pub contested: Option<String>,
	pub description: String,
	pub name: String,
	pub level: u64,
	pub sacrament: String,
	pub targetSuccesses: u64,
}

impl ToString for ThebanMiracle
{
	fn to_string(&self) -> String
	{
		return self.name.clone();
	}
}
