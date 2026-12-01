use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use data::traits::CharacterSheet;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Merit;

#[derive(Clone, PartialEq)]
pub struct CofdMeritInput<T: CharacterSheet + PartialEq + 'static>
{
	index: usize,
	key: DiffKey,
	merits: RadioSliceMut<T, Vec<Merit>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdMeritInput<T>
{
	fn render(&self) -> impl IntoElement
	{
		let merit = self.merits.read().get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let description = use_state(|| merit.description.clone()
			.unwrap_or_default());
		let dots = use_state(|| StatefulValue::from(merit.dots));
		let name = use_state(|| merit.name.clone());
		
		use_side_effect({
			let index = self.index;
			let mut merits = self.merits.clone();
			move || {
				if let Some((_, m)) = merits.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					let desc = match description.read().is_empty()
					{
						false => Some(description.read().clone()),
						true => None,
					};
					
					m.description = desc;
					m.dots = dots().one;
					m.name = name.read().clone();
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
			.margin((0.0, 0.0, 10.0, 0.0))
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))

			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(name)
							.placeholder(t!("cofd_meritsName"))
							.width(Size::flex(1.0))
					)
					
					.child(
						StatefulTrack::new(dots)
							.mode(StatefulMode::CircleOne)
							.width(Size::flex(0.2))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("cofd_meritsDescription"))
					.width(Size::flex(1.0))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> KeyExt for CofdMeritInput<T>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdMeritInput<T>
{
	pub fn new(
		index: impl Into<usize>,
		merits: impl Into<RadioSliceMut<T, Vec<Merit>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			merits: merits.into(),
		};
	}
}
