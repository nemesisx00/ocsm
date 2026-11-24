use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Merit
{
	pub name: String,
	pub description: Option<String>,
	pub dots: u64,
}

impl Merit
{
	pub fn update(&mut self, other: &Merit)
	{
		self.name = other.name.clone();
		self.description = other.description.clone();
		self.dots = other.dots;
	}
}
