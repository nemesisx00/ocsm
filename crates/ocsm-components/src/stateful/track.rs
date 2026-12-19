use data::stateful::{StatefulMode, StatefulValue};
use freya::prelude::{Alignment, ChildrenExt, Color, Component, ContainerSizeExt,
	ContainerWithContentExt, Element, EventHandler, IntoElement, Size,
	WritableUtils, rect, use_side_effect, use_state};
use freya::radio::Writable;

use super::StatefulButton;

#[derive(Clone, PartialEq)]
pub struct StatefulTrack
{
	active: bool,
	buttonsPerRow: u64,
	color: Option<Color>,
	crossAlign: Alignment,
	fill: Option<Color>,
	mainAlign: Alignment,
	mode: StatefulMode,
	rowCrossAlign: Alignment,
	rowMainAlign: Alignment,
	spacer: bool,
	value: Writable<StatefulValue>,
	valueMax: u64,
	valueMin: u64,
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
				rows.push(generateRow(dots, self.rowCrossAlign.clone(), self.rowMainAlign.clone()));
				dots = vec![];
			}

			if self.spacer && i % 5 == 0 && i > 0 && !dots.is_empty()
			{
				dots.push(rect().width(Size::px(12.0)).into());
			}
			
			dots.push(generateDot(
				i,
				value(),
				self.mode,
				self.active,
				{
					let min = self.valueMin;
					let mode = self.mode;
					move |_| {
						let previous = value().value(mode, i);
						value.write().set(mode, i, previous);
						value.write().truncateMin(max(), min);
					}
				},
				self.color,
				self.fill,
			).into());
		}
		
		// Make sure to add the last row
		if !dots.is_empty()
		{
			rows.push(generateRow(
				dots,
				self.rowCrossAlign.clone(),
				self.rowMainAlign.clone()
			));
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
			.cross_align(self.crossAlign.clone())
			.main_align(self.mainAlign.clone())
			.spacing(2.0)
			.vertical()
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
			buttonsPerRow: 5,
			color: None,
			crossAlign: Alignment::Center,
			fill: None,
			mainAlign: Default::default(),
			mode: Default::default(),
			rowCrossAlign: Alignment::Center,
			rowMainAlign: Default::default(),
			spacer: Default::default(),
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
	
	pub fn color(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.color = value.into();
		return self;
	}
	
	pub fn fill(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.fill = value.into();
		return self;
	}
	
	pub fn buttonsPerRow(mut self, count: impl Into<u64>) -> Self
	{
		self.buttonsPerRow = count.into();
		return self;
	}
	
	pub fn crossAlign(mut self, alignment: impl Into<Alignment>) -> Self
	{
		self.crossAlign = alignment.into();
		return self;
	}
	
	pub fn mainAlign(mut self, alignment: impl Into<Alignment>) -> Self
	{
		self.mainAlign = alignment.into();
		return self;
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
	
	pub fn rowCrossAlign(mut self, alignment: impl Into<Alignment>) -> Self
	{
		self.rowCrossAlign = alignment.into();
		return self;
	}
	
	pub fn rowMainAlign(mut self, alignment: impl Into<Alignment>) -> Self
	{
		self.rowMainAlign = alignment.into();
		return self;
	}
	
	pub fn spacer(mut self, value: impl Into<bool>) -> Self
	{
		self.spacer = value.into();
		return self;
	}
	
	pub fn width(mut self, size: impl Into<Size>) -> Self
	{
		self.width = size.into();
		return self;
	}
}

fn generateDot(
	i: u64,
	value: impl Into<StatefulValue>,
	mode: impl Into<StatefulMode>,
	active: impl Into<bool>,
	pressHandler: impl Into<EventHandler<u64>>,
	color: impl Into<Option<Color>>,
	fill: impl Into<Option<Color>>,
) -> Element
{
	let dotSize = Size::px(18.0);
	return StatefulButton::new(i, mode.into(), value, pressHandler)
		.active(active.into())
		.color(color.into())
		.fill(fill.into())
		.height(dotSize.clone())
		.width(dotSize)
		.into();
}

fn generateRow(
	dots: impl Into<Vec<Element>>,
	cross: impl Into<Alignment>,
	main: impl Into<Alignment>,
) -> Element
{
	return rect()
		.children(dots.into())
		.cross_align(cross.into())
		.horizontal()
		.main_align(main.into())
		.spacing(2.0)
		.width(Size::Fill)
		.into();
}
