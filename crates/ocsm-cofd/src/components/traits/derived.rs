use components::input::NumericInput;
use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::{Input, InputValidator};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::label::label;
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, WritableUtils, use_side_effect,
	use_state};
use freya::radio::{Writable, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdDerivedTraits;

impl Component for CofdDerivedTraits
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let armor = use_state(|| sheet.read().armor.clone());
		let mut beats = use_state(|| StatefulValue::from(sheet.read().beats));
		let mut defense = use_state(|| sheet.read().calculateDefense().to_string());
		let mut experience = use_state(|| sheet.read().experience as i64);
		let mut initiative = use_state(|| sheet.read().calculateInitiativeMod().to_string());
		let size = use_state(|| sheet.read().size as i64);
		let mut speed = use_state(|| sheet.read().calculateSpeed().to_string());
		
		defense.set_if_modified(sheet.read().calculateDefense().to_string());
		initiative.set_if_modified(sheet.read().calculateInitiativeMod().to_string());
		speed.set_if_modified(sheet.read().calculateSpeed().to_string());
		
		let labelWidth = Size::flex(0.35);
		
		let mut beatCount = beats().one;
		let mut experienceCount = experience() as u64;
		
		if beatCount >= 5
		{
			experienceCount += 1;
			beatCount = 0;
		}
		
		if beatCount != beats().one
		{
			beats.set(beatCount.into());
			experience.set(experienceCount as i64);
		}
		
		use_side_effect(move || {
			sheet.write().armor = armor.read().clone();
			sheet.write().beats = beats().one;
			sheet.write().experience = experience() as u64;
			sheet.write().size = size() as u64;
		});
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.direction(Direction::Horizontal)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.text(t!("cofd_traitsExperience"))
							.width(labelWidth.clone())
					)
					
					.child(
						NumericInput::new(experience)
							.min(0)
							.width(Size::flex(0.6))
					)
					
					.child(
						StatefulTrack::new(beats)
							.mode(StatefulMode::BoxOne)
							.minimumValue(0u64)
							.width(Size::flex(0.4))
					)
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.direction(Direction::Horizontal)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.text(t!("cofd_traitsSize"))
							.width(labelWidth.clone())
					)
					
					.child(
						NumericInput::new(size)
							.max(100)
							.min(1)
							.width(Size::flex(1.0))
					)
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.direction(Direction::Horizontal)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.text(t!("cofd_traitsArmor"))
							.width(labelWidth.clone())
					)
					
					.child(
						Input::new(armor)
							.width(Size::flex(1.0))
					)
			)
			
			.child(self.generateDisplayRow(t!("cofd_traitsDefense"), labelWidth.clone(), defense))
			.child(self.generateDisplayRow(t!("cofd_traitsInitiative"), labelWidth.clone(), initiative))
			.child(self.generateDisplayRow(t!("cofd_traitsSpeed"), labelWidth.clone(), speed));
	}
}

impl CofdDerivedTraits
{
	pub fn new() -> Self
	{
		return Self {};
	}
	
	fn generateDisplayRow(&self, labelText: impl Into<String>, labelWidth: impl Into<Size>, value: impl Into<Writable<String>>) -> Rect
	{
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.direction(Direction::Horizontal)
			.width(Size::flex(1.0))
			
			.child(
				label()
					.text(labelText.into())
					.width(labelWidth.into())
			)
			
			.child(
				Input::new(value.into())
					.on_validate(move |validator: InputValidator| validator.set_valid(false))
					.width(Size::flex(1.0))
			)
	}
}
