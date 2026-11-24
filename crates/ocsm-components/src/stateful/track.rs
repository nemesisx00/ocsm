use data::stateful::{StatefulMode, StatefulValue};
use freya::prelude::{Alignment, ChildrenExt, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, Direction, Element, EventHandler,
	IntoElement, Size, WritableUtils, rect, use_side_effect, use_state};
use freya::radio::Writable;

use super::StatefulButton;

#[derive(Clone, PartialEq)]
pub struct StatefulTrack
{
	active: bool,
	alignment: Alignment,
	mode: StatefulMode,
	valueMax: u64,
	valueMin: u64,
	buttonsPerRow: u64,
	value: Writable<StatefulValue>,
	width: Size,
}

impl Component for StatefulTrack
{
	fn render(&self) -> impl IntoElement
	{
		let mut value = use_state(|| self.value.read().cloned());
		let mut max = use_state(|| self.valueMax);
		
		if self.valueMax != max()
		{
			max.set_if_modified(self.valueMax);
			let mut newValue = value();
			newValue.truncateMin(max(), self.valueMin);
			value.set_if_modified(newValue);
		}
		
		// React to external changes to the value
		{
			let mut newValue = self.value.read().cloned();
			newValue.truncateMin(max(), self.valueMin);
			value.set_if_modified(newValue);
		}
		
		let mut rows = vec![];
		let mut dots = vec![];
		
		for i in 0..max()
		{
			if i % self.buttonsPerRow == 0 && i > 0
			{
				rows.push(self.generateRow(dots));
				dots = vec![];
			}
			
			dots.push(self.generateDot(i, value(), {
				let min = self.valueMin;
				let mode = self.mode;
				move |_| {
					let previous = value().value(mode, i);
					value.write().set(mode, i, previous);
					value.write().truncateMin(max(), min);
				}
			}).into());
		}
		
		// Make sure to add the last row
		if !dots.is_empty()
		{
			rows.push(self.generateRow(dots));
		}
		
		use_side_effect({
			let min = self.valueMin;
			let mut mutValue = self.value.clone();
			move || {
				let mut newValue = value();
				newValue.truncateMin(max(), min);
				mutValue.set_if_modified(newValue);
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(self.alignment.clone())
			.direction(Direction::Vertical)
			.spacing(2.0)
			.width(self.width.clone())
			
			.children(rows);
	}
}

impl StatefulTrack
{
	pub fn new(value: impl Into<Writable<StatefulValue>>) -> Self
	{
		let value = value.into();
		
		return Self
		{
			active: true,
			alignment: Default::default(),
			buttonsPerRow: 5,
			mode: Default::default(),
			value,
			valueMax: 5,
			valueMin: Default::default(),
			width: Default::default(),
		};
	}
	
	pub fn active(mut self, active: impl Into<bool>) -> Self
	{
		self.active = active.into();
		return self;
	}
	
	pub fn alignment(mut self, alignment: impl Into<Alignment>) -> Self
	{
		self.alignment = alignment.into();
		return self;
	}
	
	pub fn buttonsPerRow(mut self, count: impl Into<u64>) -> Self
	{
		self.buttonsPerRow = count.into();
		return self;
	}
	
	fn generateDot(&self,
		i: u64,
		value: impl Into<StatefulValue>,
		pressHandler: impl Into<EventHandler<u64>>
	) -> Element
	{
		let dotSize = Size::px(18.0);
		return StatefulButton::new(i, self.mode, value, pressHandler)
			.active(self.active)
			.height(dotSize.clone())
			.width(dotSize)
			.into();
	}
	
	fn generateRow(&self, dots: Vec<Element>) -> Element
	{
		return rect()
			.children(dots)
			.cross_align(Alignment::Center)
			.direction(Direction::Horizontal)
			.main_align(Alignment::Center)
			.spacing(2.0)
			.width(Size::flex(1.0))
			.into();
	}
	
	pub fn maximumValue(mut self, max: impl Into<u64>) -> Self
	{
		self.valueMax = max.into();
		return self;
	}
	
	pub fn minimumValue(mut self, min: impl Into<u64>) -> Self
	{
		self.valueMin = min.into();
		return self;
	}
	
	pub fn mode(mut self, mode: impl Into<StatefulMode>) -> Self
	{
		self.mode = mode.into();
		return self;
	}
	
	pub fn width(mut self, size: impl Into<Size>) -> Self
	{
		self.width = size.into();
		return self;
	}
}
