use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::data::DisciplineNames;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Discipline
{
	pub name: DisciplineNames,
	pub value: u64,
}

impl PartialOrd for Discipline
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

impl Discipline
{
	pub fn new(name: impl Into<DisciplineNames>) -> Self
	{
		return Self
		{
			name: name.into(),
			..Default::default()
		};
	}
}
