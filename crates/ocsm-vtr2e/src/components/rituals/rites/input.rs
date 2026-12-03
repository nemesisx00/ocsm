use components::input::NumericInput;
use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, TextAlign,
	use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct CruacRiteInput
{
	index: usize,
	key: DiffKey,
}

impl Component for CruacRiteInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let rite = sheet.read().rites.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let contested = use_state(|| rite.contested.unwrap_or_default());
		let description = use_state(|| rite.description.clone());
		let level = use_state(|| StatefulValue::from(rite.level));
		let name = use_state(|| rite.name.clone());
		let targetSuccesses = use_state(|| rite.targetSuccesses as i64);
		
		use_side_effect({
			let index = self.index;
			move || if let Some(rite) = sheet.write().rites.get_mut(index)
			{
				rite.contested = match contested.read().is_empty()
				{
					false => None,
					true => Some(contested.read().clone()),
				};
				rite.description = description.read().clone();
				rite.level = level().one;
				rite.name = name.read().clone();
				rite.targetSuccesses = targetSuccesses() as u64;
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::SpaceBetween)
			.vertical()
			.spacing(5.0)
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
							.placeholder(t!("vtr2e_ritualName"))
							.width(Size::flex(1.0))
					)
					/*
					.child(
						label()
							.text(t!("vtr2e_ritualLevel"))
							.text_align(TextAlign::End)
							.width(Size::flex(0.075))
					)
					*/
					.child(
						StatefulTrack::new(level)
							.minimumValue(1u64)
							.mode(StatefulMode::CircleOne)
							.rowMainAlign(Alignment::Center)
							.width(Size::px(125.0))
					)
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(contested)
							.placeholder(t!("vtr2e_ritualContested"))
							.width(Size::flex(1.0))
					)
					
					.child(
						label()
							.text(t!("vtr2e_ritualTargetSuccesses"))
							.text_align(TextAlign::End)
							.width(Size::flex(0.22))
					)
					
					.child(
						NumericInput::new(targetSuccesses)
							.min(1)
							.width(Size::flex(0.2))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("vtr2e_ritualDescription"))
					.width(Size::flex(1.0))
			)
	}
}

impl KeyExt for CruacRiteInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CruacRiteInput
{
	pub fn new(
		index: impl Into<usize>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
		};
	}
}
