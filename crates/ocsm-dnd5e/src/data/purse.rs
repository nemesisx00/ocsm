use serde::{Deserialize, Serialize};

use super::currency::Dnd5eCurrency;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Dnd5eCoinPurse
{
	pub copper: u32,
	pub electrum: u32,
	pub gold: u32,
	pub platinum: u32,
	pub silver: u32,
}

impl Dnd5eCoinPurse
{
	fn add(&mut self, target: Dnd5eCurrency, value: u32)
	{
		match target
		{
			Dnd5eCurrency::Copper => self.copper += value,
			Dnd5eCurrency::Electrum => self.electrum += value,
			Dnd5eCurrency::Gold => self.gold += value,
			Dnd5eCurrency::Platinum => self.platinum += value,
			Dnd5eCurrency::Silver => self.silver += value,
		}
	}
	
	pub fn normalize(&mut self, target: impl Into<Dnd5eCurrency>)
	{
		let target = target.into();
		
		let (remainder, value) = Dnd5eCurrency::convert(self.copper, Dnd5eCurrency::Copper, target);
		self.copper = remainder;
		self.add(target, value);
		
		let (remainder, value) = Dnd5eCurrency::convert(self.silver, Dnd5eCurrency::Silver, target);
		self.silver = remainder;
		self.add(target, value);
		
		let (remainder, value) = Dnd5eCurrency::convert(self.electrum, Dnd5eCurrency::Electrum, target);
		self.electrum = remainder;
		self.add(target, value);
		
		let (remainder, value) = Dnd5eCurrency::convert(self.gold, Dnd5eCurrency::Gold, target);
		self.gold = remainder;
		self.add(target, value);
		
		let (remainder, value) = Dnd5eCurrency::convert(self.platinum, Dnd5eCurrency::Platinum, target);
		self.platinum = remainder;
		self.add(target, value);
	}
}

#[cfg(test)]
mod tests
{
	use super::*;
	
	#[test]
	fn testNormalize()
	{
		let mut instance = Dnd5eCoinPurse
		{
			copper: 12,
			silver: 8,
			electrum: 3,
			gold: 17,
			platinum: 2,
		};
		
		let expected = Dnd5eCoinPurse
		{
			copper: 12,
			silver: 8,
			electrum: 1,
			gold: 38,
			platinum: 0,
		};
		
		instance.normalize(Dnd5eCurrency::Gold);
		assert_eq!(expected, instance);
		
		let expected = Dnd5eCoinPurse
		{
			copper: 2,
			silver: 394,
			electrum: 0,
			gold: 0,
			platinum: 0,
		};
		
		instance.normalize(Dnd5eCurrency::Silver);
		assert_eq!(expected, instance);
		
		let expected = Dnd5eCoinPurse
		{
			copper: 3942,
			silver: 0,
			electrum: 0,
			gold: 0,
			platinum: 0,
		};
		
		instance.normalize(Dnd5eCurrency::Copper);
		assert_eq!(expected, instance);
	}
}
