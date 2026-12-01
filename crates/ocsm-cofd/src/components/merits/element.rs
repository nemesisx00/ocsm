use components::buttons::IconButton;
use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::RadioSliceMut;
use freya::torin::size::Size;

use crate::data::Merit;
use super::input::CofdMeritInput;

#[derive(Clone, PartialEq)]
pub struct CofdMeritsElement<T: CharacterSheet + PartialEq + 'static>
{
	list: RadioSliceMut<T, Vec<Merit>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdMeritsElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let list = self.list.read()
			.clone()
			.into_iter()
			.enumerate();
		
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
					
					.child(t!("cofd_meritsLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut list = self.list.clone();
								move |_| list.write().push(Default::default())
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut list = self.list.clone();
								move |_| _ = list.write().pop()
							})
					)
			)
			
			.children(list
				.map(|(i, _)| CofdMeritInput::new(i, self.list.clone()).key(i))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdMeritsElement<T>
{
	pub fn new(
		merits: impl Into<RadioSliceMut<T, Vec<Merit>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			list: merits.into(),
		};
	}
}
