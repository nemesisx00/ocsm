use data::game::GameSystem;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdAspirationInput
{
	index: usize,
	key: DiffKey,
}

impl Component for CofdAspirationInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let value = use_state(|| match sheet.read().aspirations.get(self.index)
		{
			None => String::default(),
			Some(val) => val.clone(),
		});
		
		use_side_effect({
			let index = self.index;
			move || if let Some(aspiration) = sheet.write().aspirations.get_mut(index)
			{
				*aspiration = value.read().clone();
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

impl KeyExt for CofdAspirationInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CofdAspirationInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
		};
	}
}
