use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CustomDiscipline
{
	pub description: String,
	pub name: String,
	pub value: u64,
}

impl PartialOrd for CustomDiscipline
{
	fn partial_cmp(&self, other: &Self) -> Option<Ordering>
	{
		return match self.name.partial_cmp(&other.name)
		{
			None => self.value.partial_cmp(&other.value),
			
			Some(order) => match order
			{
				Ordering::Equal => self.value.partial_cmp(&other.value),
				_ => Some(order),
			}
		}
	}
}

impl ToString for CustomDiscipline
{
	fn to_string(&self) -> String
	{
		return self.name.clone();
	}
}

impl CustomDiscipline
{
	pub fn new(name: impl Into<String>) -> Self
	{
		return Self
		{
			name: name.into(),
			..Default::default()
		};
	}
}
