use freya::radio::RadioChannel;
use serde::{Deserialize, Serialize};
use crate::game::GameSystem;
use crate::stateful::{StateValue, StatefulMode};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct StatefulValue
{
	pub one: u64,
	pub two: u64,
	pub three: u64,
}

impl Default for StatefulValue
{
	fn default() -> Self
	{
		return Self
		{
			one: Default::default(),
			two: Default::default(),
			three: Default::default(),
		};
	}
}

impl From<u32> for StatefulValue
{
	fn from(value: u32) -> Self
	{
		return Self
		{
			one: value as u64,
			..Default::default()
		};
	}
}

impl From<u64> for StatefulValue
{
	fn from(value: u64) -> Self
	{
		return Self
		{
			one: value,
			..Default::default()
		};
	}
}

impl RadioChannel<StatefulValue> for GameSystem {}

impl StatefulValue
{
	pub fn set(
		&mut self,
		mode: StatefulMode,
		index: u64,
		previous: Option<StateValue>,
	)
	{
		match mode
		{
			StatefulMode::BoxOne
			| StatefulMode::CircleOne => match self.one == index + 1
			{
				false => self.one = index + 1,
				true => match previous
				{
					None => self.one = index + 1,
					Some(_) => self.one = index,
				}
			}
			
			StatefulMode::BoxTwo => {
				let mut value = self.two as i32 - index as i32;
				match value > 0
				{
					false => {
						value = self.two as i32 + self.one as i32 - index as i32;
						match value > 0
						{
							false => self.one += 1,
							
							true => {
								if self.one > 0
								{
									self.one -= 1;
								}
								self.two += 1;
							}
						}
					},
					
					true => if self.two > 0
					{
						self.two -= 1;
					}
				}
			}
			
			StatefulMode::BoxThree => {
				let mut value = self.three as i32 - index as i32;
				match value > 0
				{
					false => {
						value = self.three as i32 + self.two as i32 - index as i32;
						match value > 0
						{
							false => {
								value = self.three as i32 + self.two as i32 + self.one as i32 - index as i32;
								match value > 0
								{
									false => self.one += 1,
									true => {
										if self.one > 0
										{
											self.one -= 1;
										}
										
										self.two += 1;
									}
								}
							},
							
							true => {
								if self.two > 0
								{
									self.two -= 1;
								}
								self.three += 1;
							}
						}
					}
					
					true => if self.three > 0
					{
						self.three -= 1;
					}
				}
			}
			
			StatefulMode::CircleThree => match previous
			{
				None => self.one = 1,
				Some(val) => match val
				{
					StateValue::CircleHalf => self.one = 2,
					StateValue::CircleOne => self.one = 3,
					StateValue::CircleRed => self.one = 0,
					_ => {}
				}
			}
		}
	}
	
	pub fn truncate(&mut self, max: u64)
	{
		self.truncateMin(max, 0);
	}
	
	pub fn truncateMin(&mut self, max: u64, min: u64)
	{
		if self.three > max
		{
			self.three = max;
			self.two = 0;
			self.one = 0;
		}
		else if self.three + self.two > max
		{
			self.two = max - self.three;
			self.one = 0;
		}
		else if self.three + self.two + self.one > max
		{
			self.one = max - self.three - self.two;
		}
		
		if self.one < min
		{
			self.one = min;
		}
	}
	
	/// Determine the correct `StateValue` within a `StatefulTrack` based on
	/// the given mode and index.
	/// 
	/// Always returns `None` for mode `StatefulMode::CircleThree` as this mode
	/// is intended to be used on standalone `StatefulButton`s and not within
	/// `StatefulTrack`s
	pub fn value(&self, mode: StatefulMode, index: u64) -> Option<StateValue>
	{
		let _ = index;
		return match mode
		{
			StatefulMode::BoxOne => {
				let value = self.one as i32 - index as i32;
				match value > 0
				{
					false => None,
					true => Some(StateValue::BoxTwo),
				}
			}
			
			StatefulMode::BoxTwo => {
				let mut value = self.two as i32 - index as i32;
				match value > 0
				{
					true => Some(StateValue::BoxTwo),
					false => {
						value = self.two as i32 + self.one as i32 - index as i32;
						match value > 0
						{
							false => None,
							true => Some(StateValue::BoxOne)
						}
					}
				}
			}
			
			StatefulMode::BoxThree => {
				let mut value = self.three as i32 - index as i32;
				
				match value > 0
				{
					true => Some(StateValue::BoxThree),
					false => {
						value = self.three as i32 + self.two as i32 - index as i32;
						match value > 0
						{
							true => Some(StateValue::BoxTwo),
							false => {
								value = self.three as i32 + self.two as i32 + self.one as i32 - index as i32;
								match value > 0
								{
									false => None,
									true => Some(StateValue::BoxOne)
								}
							},
						}
					}
				}
			}
			
			StatefulMode::CircleOne => {
				let value = self.one as i32 - index as i32;
				match value > 0
				{
					false => None,
					true => Some(StateValue::CircleOne),
				}
			}
			
			StatefulMode::CircleThree => None,
		};
	}
}

#[cfg(test)]
mod tests
{
	use super::*;
	
	#[test]
	fn truncateMin()
	{
		let expected = StatefulValue { one: 2, ..Default::default() };
		let mut value = StatefulValue::default();
		value.truncateMin(5, 2);
		
		assert_eq!(expected, value);
	}
	
	#[test]
	fn truncate()
	{
		let max = 5;
		let aboveMax = 6;
		
		let mut expected = StatefulValue { one: 1, two: 2, three: 2, ..Default::default() };
		let mut value = StatefulValue { one: aboveMax, two: 2, three: 2, ..Default::default() };
		value.truncate(max);
		
		assert_eq!(expected, value);
		
		expected = StatefulValue { one: 0, two: 3, three: 2, ..Default::default() };
		value = StatefulValue { one: aboveMax, two: aboveMax, three: 2, ..Default::default() };
		value.truncate(max);
		
		assert_eq!(expected, value);
		
		expected = StatefulValue { one: 0, two: 0, three: 5, ..Default::default() };
		value = StatefulValue { one: aboveMax, two: aboveMax, three: aboveMax, ..Default::default() };
		value.truncate(max);
		
		assert_eq!(expected, value);
	}
}
