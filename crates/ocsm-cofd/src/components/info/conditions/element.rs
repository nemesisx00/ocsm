use components::buttons::IconButton;
use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::use_radio;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::sheet::CofdSheet;
use super::input::CofdConditionInput;

#[derive(Clone, PartialEq)]
pub struct CofdConditionsElement;

impl Component for CofdConditionsElement
{
	fn render(&self) -> impl IntoElement
	{
		let sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let mut inputs = vec![];
		for (i, _) in sheet.read().conditions.iter().enumerate()
		{
			inputs.push(CofdConditionInput::new(i));
		}
		
		return rect()
			.direction(Direction::Vertical)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.direction(Direction::Horizontal)
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(t!("cofd_conditionsLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| sheet.write().conditions.push(String::default())
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| _ = sheet.write().conditions.pop()
							})
					)
			)
			
			.children(inputs);
	}
}

impl CofdConditionsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
