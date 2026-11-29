use components::stateful::StatefulTrack;
use data::stateful::{StatefulMode, StatefulValue};
use freya::elements::extensions::{ChildrenExt, ContainerConstraintsExt,
	ContainerPositionExt, ContainerSizeExt, ContainerWithContentExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::Writable;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

#[derive(Clone, PartialEq)]
pub struct DotsRow
{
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
			.center()
			.content(Content::Flex)
			.horizontal()
			.main_align(Alignment::SpaceEvenly)
			.margin((0.0, 50.0, 0.0, 25.0))
			.width(Size::flex(1.0))
			
			.child(
				label()
					.min_width(Size::px(130.0))
					.text(self.label.clone())
			)
			
			.child(
				StatefulTrack::new(statefulValue)
					.alignment(Alignment::SpaceAround)
					.maximumValue(self.max)
					.minimumValue(self.min)
					.mode(StatefulMode::CircleOne)
			);
	}
}

impl DotsRow
{
	pub fn new(label: impl Into<String>, value: impl Into<Writable<u64>>) -> Self
	{
		return Self
		{
			label: label.into(),
			max: 5,
			min: Default::default(),
			value: value.into(),
		};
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
