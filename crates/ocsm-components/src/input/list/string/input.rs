use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

#[derive(Clone, PartialEq)]
pub struct StringListInput<T: CharacterSheet + PartialEq + 'static>
{
	index: usize,
	key: DiffKey,
	radio: RadioSliceMut<T, Vec<String>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for StringListInput<T>
{
	fn render(&self) -> impl IntoElement
	{
		let value = use_state(|| self.radio.read().get(self.index).cloned().unwrap_or_default());
		
		use_side_effect({
			let index = self.index;
			let mut radio = self.radio.clone();
			move || {
				if let Some(string) = radio.write().get_mut(index)
				{
					*string = value.read().clone();
				}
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
			)
	}
}

impl<T: CharacterSheet + PartialEq + 'static> KeyExt for StringListInput<T>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<T: CharacterSheet + PartialEq + 'static> StringListInput<T>
{
	pub fn new(
		index: impl Into<usize>,
		radio: impl Into<RadioSliceMut<T, Vec<String>, GameSystem>>
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
			radio: radio.into()
		};
	}
}
