use data::game::GameSystem;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdConditionInput
{
	index: usize,
}

impl Component for CofdConditionInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let value = use_state(|| match sheet.read().conditions.get(self.index)
		{
			None => String::default(),
			Some(val) => val.clone(),
		});
		
		use_side_effect({
			let index = self.index;
			move || if let Some(condition) = sheet.write().conditions.get_mut(index)
			{
				*condition = value.read().clone();
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.horizontal()
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				Input::new(value)
					.width(Size::flex(1.0))
			);
	}
}

impl CofdConditionInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into()
		};
	}
}
