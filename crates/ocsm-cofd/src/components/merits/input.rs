use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::merit::Merit;
use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdMeritInput
{
	index: usize,
	key: DiffKey,
}

impl Component for CofdMeritInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let merit = sheet.read().merits.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let description = use_state(|| merit.description.clone()
			.unwrap_or_default());
		let dots = use_state(|| StatefulValue::from(merit.dots));
		let name = use_state(|| merit.name.clone());
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some((_, m)) = sheet.write().merits.iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					let desc = match description.read().is_empty()
					{
						false => Some(description.read().clone()),
						true => None,
					};
					
					m.update(&Merit
					{
						description: desc,
						dots: dots().one,
						name: name.read().clone(),
					});
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.margin((0.0, 0.0, 10.0, 0.0))
			.spacing(5.0)
			.width(Size::flex(1.0))

			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.direction(Direction::Horizontal)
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

impl KeyExt for CofdMeritInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CofdMeritInput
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
