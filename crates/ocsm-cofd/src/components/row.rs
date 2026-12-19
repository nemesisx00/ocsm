use components::stateful::StatefulTrack;
use data::stateful::{StatefulMode, StatefulValue};
use freya::elements::extensions::{ChildrenExt, ContainerConstraintsExt,
	ContainerSizeExt, ContainerWithContentExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::prelude::{Color, Component, IntoElement, use_side_effect, use_state};
use freya::radio::Writable;
use freya::torin::alignment::Alignment;
use freya::torin::size::Size;

#[derive(Clone, PartialEq)]
pub struct DotsRow
{
	color: Option<Color>,
	fill: Option<Color>,
	label: String,
	max: u64,
	min: u64,
	value: Writable<u64>,
}

impl Component for DotsRow
{
	fn render(&self) -> impl IntoElement
	{
		let statefulValue = use_state(|| StatefulValue::from(self.value.read().cloned()));
		
		use_side_effect({
			let mut value = self.value.clone();
			move || *value.write() = statefulValue().one
		});
		
		return rect()
			.cross_align(Alignment::Center)
			.horizontal()
			.main_align(Alignment::SpaceAround)
			.spacing(10.0)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.horizontal()
					.main_align(Alignment::End)
					.min_width(Size::px(100.0))
					.width(Size::percent(50.0))
					
					.child(
						label()
							.text(self.label.clone())
							.min_width(Size::px(100.0))
					)
			)
			
			.child(
				StatefulTrack::new(statefulValue)
					.color(self.color)
					.fill(self.fill)
					.maximumValue(self.max)
					.minimumValue(self.min)
					.mode(StatefulMode::CircleOne)
					.width(Size::percent(50.0))
			);
	}
}

impl DotsRow
{
	pub fn new(label: impl Into<String>, value: impl Into<Writable<u64>>) -> Self
	{
		return Self
		{
			color: None,
			fill: None,
			label: label.into(),
			max: 5,
			min: Default::default(),
			value: value.into(),
		};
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
	
	pub fn max(mut self, max: impl Into<u64>) -> Self
	{
		self.max = max.into();
		return self;
	}
	
	pub fn min(mut self, min: impl Into<u64>) -> Self
	{
		self.min = min.into();
		return self;
	}
}
