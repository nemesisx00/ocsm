use components::input::NumericInput;
use data::game::GameSystem;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt, ContainerWithContentExt};
use freya::elements::label::label;
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::{Writable, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdDetailsElement;

impl Component for CofdDetailsElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let age = use_state(|| sheet.read().age as i64);
		let characterName = use_state(|| sheet.read().name.clone());
		let chronicle = use_state(|| sheet.read().chronicle.clone());
		let concept = use_state(|| sheet.read().concept.clone());
		let faction = use_state(|| sheet.read().faction.clone());
		let groupName = use_state(|| sheet.read().group.clone());
		let playerName = use_state(|| sheet.read().player.clone());
		let vice = use_state(|| sheet.read().vice.clone());
		let virtue = use_state(|| sheet.read().virtue.clone());
		
		let labelWidth = Size::flex(0.3);
		
		use_side_effect(move || {
			sheet.write().age = age() as u64;
			sheet.write().name = characterName.read().clone();
			sheet.write().chronicle = chronicle.read().clone();
			sheet.write().concept = concept.read().clone();
			sheet.write().faction = faction.read().clone();
			sheet.write().group = groupName.read().clone();
			sheet.write().player = playerName.read().clone();
			sheet.write().vice = vice.read().clone();
			sheet.write().virtue = virtue.read().clone();
		});
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(self.generateStringRow(t!("cofd_detailsCharacterName"), labelWidth.clone(), characterName))
			.child(self.generateStringRow(t!("cofd_detailsPlayerName"), labelWidth.clone(), playerName))
			.child(self.generateStringRow(t!("cofd_detailsConcept"), labelWidth.clone(), concept))
			.child(self.generateStringRow(t!("cofd_detailsVirtue"), labelWidth.clone(), virtue))
			.child(self.generateStringRow(t!("cofd_detailsVice"), labelWidth.clone(), vice))
			.child(self.generateStringRow(t!("cofd_detailsChronicle"), labelWidth.clone(), chronicle))
			.child(self.generateStringRow(t!("cofd_detailsFaction"), labelWidth.clone(), faction))
			.child(self.generateStringRow(t!("cofd_detailsGroupName"), labelWidth.clone(), groupName))
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.direction(Direction::Horizontal)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.text(t!("cofd_detailsAge"))
							.width(labelWidth.clone())
					)
					
					.child(
						NumericInput::new(age)
							.min(0)
							.width(Size::flex(1.0))
					)
			)
		;
	}
}

impl CofdDetailsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}

	fn generateStringRow(&self, labelText: impl Into<String>, labelWidth: impl Into<Size>, state: impl Into<Writable<String>>) -> Rect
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
				Input::new(state.into())
					.width(Size::flex(1.0))
			);
	}
}
