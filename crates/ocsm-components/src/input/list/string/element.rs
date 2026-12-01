use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::RadioSliceMut;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::buttons::IconButton;
use crate::input::list::string::input::StringListInput;

#[derive(Clone, PartialEq)]
pub struct StringList<T: CharacterSheet + PartialEq + 'static>
{
	label: String,
	list: RadioSliceMut<T, Vec<String>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for StringList<T>
{
	fn render(&self) -> impl IntoElement
	{
		let list = self.list.read()
			.clone()
			.into_iter()
			.enumerate();
		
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
					
					.child(self.label.clone())
					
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
				.map(|(i, _)| StringListInput::new(i, self.list.clone()).key(i))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> StringList<T>
{
	pub fn new(
		label: impl Into<String>,
		list: impl Into<RadioSliceMut<T, Vec<String>, GameSystem>>
	) -> Self
	{
		return Self
		{
			label: label.into(),
			list: list.into(),
		};
	}
}
