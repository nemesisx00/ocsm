use components::buttons::IconButton;
use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::use_radio;
use freya::torin::size::Size;

use crate::components::info::conditions::input::Vtr2eConditionInput;
use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct Vtr2eConditionsElement;

impl Component for Vtr2eConditionsElement
{
	fn render(&self) -> impl IntoElement
	{
		let sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let mut inputs = vec![];
		for (i, _) in sheet.read().conditions.iter().enumerate()
		{
			inputs.push(Vtr2eConditionInput::new(i));
		}
		
		return rect()
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.horizontal()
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
								move |_| sheet.write().conditions.push(Default::default())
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

impl Vtr2eConditionsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
