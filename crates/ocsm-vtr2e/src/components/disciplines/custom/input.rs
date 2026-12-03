use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct CustomDisciplineInput
{
	index: usize,
	key: DiffKey,
}

impl Component for CustomDisciplineInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let discipline = sheet.read().customDisciplines.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let description = use_state(|| discipline.description.clone());
		let name = use_state(|| discipline.name.clone());
		let value = use_state(|| StatefulValue::from(discipline.value));
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some(discipline) = sheet.write().customDisciplines.get_mut(index)
				{
					discipline.description = description.read().clone();
					discipline.name = name.read().clone();
					discipline.value = value().one;
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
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
							.placeholder(t!("vtr2e_customDisciplineName"))
							.width(Size::flex(1.0))
					)
					
					.child(
						StatefulTrack::new(value)
							.mode(StatefulMode::CircleOne)
							.rowMainAlign(Alignment::Center)
							.width(Size::px(125.0))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("vtr2e_customDisciplineDescription"))
					.width(Size::flex(1.0))
			)
	}
}

impl KeyExt for CustomDisciplineInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CustomDisciplineInput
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
