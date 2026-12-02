use freya::prelude::{Component, Input, InputValidator, IntoElement, Size, WritableUtils, use_side_effect, use_state};
use freya::radio::Writable;

#[derive(Clone, PartialEq)]
pub struct NumericInput
{
	value: Writable<i64>,
	max: i64,
	min: i64,
	width: Size,
}

impl Component for NumericInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut stringValue = use_state(|| self.value.read().to_string());

		let max = self.max;
		let min = self.min;
		
		stringValue.set_if_modified(self.value.read().to_string());
		
		use_side_effect({
			let mut value = self.value.clone();
			move || if let Ok(num) = stringValue.read().clone().parse::<i64>()
			{
				*value.write() = num;
			}
		});
		
		return Input::new(stringValue)
			.on_validate(move |validator: InputValidator| validator.set_valid(match validator.text().parse::<i64>()
			{
				Err(_) => validator.text().clone() == "-",
				Ok(num) => min <= num && num <= max,
			}))
			.width(self.width.clone());
	}
}

impl NumericInput
{
	pub fn new(value: impl Into<Writable<i64>>) -> Self
	{
		return Self
		{
			value: value.into(),
			max: i64::MAX,
			min: i64::MIN,
			width: Default::default(),
		};
	}
	
	pub fn max(mut self, value: impl Into<i64>) -> Self
	{
		self.max = value.into();
		return self;
	}
	
	pub fn min(mut self, value: impl Into<i64>) -> Self
	{
		self.min = value.into();
		return self;
	}
	
	pub fn width(mut self, size: impl Into<Size>) -> Self
	{
		self.width = size.into();
		return self;
	}
}
