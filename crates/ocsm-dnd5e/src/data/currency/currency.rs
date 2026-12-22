use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
enum Dnd5eCurrencyConversionRate
{
	Divide(u32),
	Multiply(u32),
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Dnd5eCurrency
{
	#[default]
	Copper,
	Electrum,
	Gold,
	Platinum,
	Silver,
}

impl Dnd5eCurrency
{
	pub fn convert(value: u32, from: impl Into<Self>, to: impl Into<Self>) -> (u32, u32)
	{
		let from = from.into();
		let to = to.into();
		
		let rate = match from
		{
			Self::Copper => Self::copperRate(to),
			Self::Electrum => Self::electrumRate(to),
			Self::Gold => Self::goldRate(to),
			Self::Platinum => Self::platinumRate(to),
			Self::Silver => Self::silverRate(to),
		};
		
		let mut current = value;
		
		let other = match rate
		{
			Dnd5eCurrencyConversionRate::Divide(operand) => value / operand,
			Dnd5eCurrencyConversionRate::Multiply(operand) => value * operand,
		};
		
		let compare = match rate
		{
			Dnd5eCurrencyConversionRate::Divide(operand) => other * operand,
			Dnd5eCurrencyConversionRate::Multiply(operand) => other / operand,
		};
		
		match compare > current
		{
			false => current -= compare,
			true => current = 0,
		}
		
		return (current, other)
	}
	
	fn copperRate(to: impl Into<Self>) -> Dnd5eCurrencyConversionRate
	{
		return match to.into()
		{
			Self::Copper => Dnd5eCurrencyConversionRate::Divide(1),
			Self::Electrum => Dnd5eCurrencyConversionRate::Divide(50),
			Self::Gold => Dnd5eCurrencyConversionRate::Divide(100),
			Self::Platinum => Dnd5eCurrencyConversionRate::Divide(1000),
			Self::Silver => Dnd5eCurrencyConversionRate::Divide(10),
		}
	}
	
	fn electrumRate(to: impl Into<Self>) -> Dnd5eCurrencyConversionRate
	{
		return match to.into()
		{
			Self::Copper => Dnd5eCurrencyConversionRate::Multiply(50),
			Self::Electrum => Dnd5eCurrencyConversionRate::Divide(1),
			Self::Gold => Dnd5eCurrencyConversionRate::Divide(2),
			Self::Platinum => Dnd5eCurrencyConversionRate::Divide(20),
			Self::Silver => Dnd5eCurrencyConversionRate::Multiply(5),
		}
	}
	
	fn goldRate(to: impl Into<Self>) -> Dnd5eCurrencyConversionRate
	{
		return match to.into()
		{
			Self::Copper => Dnd5eCurrencyConversionRate::Multiply(100),
			Self::Electrum => Dnd5eCurrencyConversionRate::Multiply(2),
			Self::Gold => Dnd5eCurrencyConversionRate::Divide(1),
			Self::Platinum => Dnd5eCurrencyConversionRate::Divide(10),
			Self::Silver => Dnd5eCurrencyConversionRate::Multiply(10),
		}
	}
	
	fn platinumRate(to: impl Into<Self>) -> Dnd5eCurrencyConversionRate
	{
		return match to.into()
		{
			Self::Copper => Dnd5eCurrencyConversionRate::Multiply(1000),
			Self::Electrum => Dnd5eCurrencyConversionRate::Multiply(20),
			Self::Gold => Dnd5eCurrencyConversionRate::Multiply(10),
			Self::Platinum => Dnd5eCurrencyConversionRate::Divide(1),
			Self::Silver => Dnd5eCurrencyConversionRate::Multiply(100),
		}
	}
	
	fn silverRate(to: impl Into<Self>) -> Dnd5eCurrencyConversionRate
	{
		return match to.into()
		{
			Self::Copper => Dnd5eCurrencyConversionRate::Multiply(10),
			Self::Electrum => Dnd5eCurrencyConversionRate::Divide(5),
			Self::Gold => Dnd5eCurrencyConversionRate::Divide(10),
			Self::Platinum => Dnd5eCurrencyConversionRate::Divide(100),
			Self::Silver => Dnd5eCurrencyConversionRate::Divide(1),
		}
	}
}
