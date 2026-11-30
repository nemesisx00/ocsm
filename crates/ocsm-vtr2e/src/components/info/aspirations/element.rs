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
use freya::torin::size::Size;

use crate::components::info::aspirations::input::Vtr2eAspirationInput;
use crate::data::Vtr2eSheet;


#[derive(Clone, PartialEq)]
pub struct Vtr2eAspirationsElement;

impl Component for Vtr2eAspirationsElement
{
	fn render(&self) -> impl IntoElement
	{
		let sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		return rect()
			.content(Content::Flex)
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.horizontal()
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
								move |_| sheet.write().aspirations.push(Default::default())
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
					.map(|(i, _)| Vtr2eAspirationInput::new(i))
			);
	}
}

impl Vtr2eAspirationsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
