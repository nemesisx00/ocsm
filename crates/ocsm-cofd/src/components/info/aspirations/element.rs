use components::buttons::IconButton;
use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::use_radio;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::sheet::CofdSheet;
use super::input::CofdAspirationInput;

#[derive(Clone, PartialEq)]
pub struct CofdAspirationsElement;

impl Component for CofdAspirationsElement
{
	fn render(&self) -> impl IntoElement
	{
		let sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.direction(Direction::Horizontal)
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(t!("cofd_aspirationsLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| sheet.write().aspirations.push(String::default())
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
								move |_| _ = sheet.write().aspirations.pop()
							})
					)
			)
			
			.children(
				sheet.read().aspirations
					.iter()
					.enumerate()
					.map(|(i, _)| CofdAspirationInput::new(i))
			);
	}
}

impl CofdAspirationsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
