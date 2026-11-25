use anyhow::Result;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub trait CharacterSheet
{
	fn deserialize(json: impl Into<String>) -> Result<Self>
		where Self: Sized + DeserializeOwned
	{	
		return Ok(serde_json::from_str(&json.into())?);
	}
	
	fn serialize(&self) -> Result<String>
		where Self: Serialize
	{
		return Ok(serde_json::to_string_pretty(self)?);
	}
	
	fn update(&mut self, other: &Self);
}
