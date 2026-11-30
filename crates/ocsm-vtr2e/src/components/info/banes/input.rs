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

use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct Vtr2eBaneInput
{
	index: usize,
	key: DiffKey,
}

impl Component for Vtr2eBaneInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let value = use_state(|| match sheet.read().banes.get(self.index)
		{
			None => String::default(),
			Some(val) => val.clone(),
		});
		
		use_side_effect({
			let index = self.index;
			move || if let Some(bane) = sheet.write().banes.get_mut(index)
			{
				*bane = value.read().clone();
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

impl KeyExt for Vtr2eBaneInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl Vtr2eBaneInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
		};
	}
}
