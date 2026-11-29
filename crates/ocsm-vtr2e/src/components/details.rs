use data::game::GameSystem;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::label::label;
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::{Writable, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct Vtr2eDetailsElement;

impl Component for Vtr2eDetailsElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let bloodline = use_state(|| sheet.read().bloodline.clone());
		let characterName = use_state(|| sheet.read().name.clone());
		let chronicle = use_state(|| sheet.read().chronicle.clone());
		let clan = use_state(|| sheet.read().clan.clone());
		let concept = use_state(|| sheet.read().concept.clone());
		let covenant = use_state(|| sheet.read().covenant.clone());
		let dirge = use_state(|| sheet.read().dirge.clone());
		let mask = use_state(|| sheet.read().mask.clone());
		let playerName = use_state(|| sheet.read().player.clone());
		
		use_side_effect(move || {
			sheet.write().bloodline = bloodline.read().clone();
			sheet.write().name = characterName.read().clone();
			sheet.write().chronicle = chronicle.read().clone();
			sheet.write().clan = clan.read().clone();
			sheet.write().concept = concept.read().clone();
			sheet.write().covenant = covenant.read().clone();
			sheet.write().dirge = dirge.read().clone();
			sheet.write().mask = mask.read().clone();
			sheet.write().player = playerName.read().clone();
		});
		
		let labelWidth = Size::flex(0.3);
		
		return rect()
			.content(Content::Flex)
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(generateStringRow(t!("vtr2e_detailsCharacterName"), labelWidth.clone(), characterName))
			.child(generateStringRow(t!("vtr2e_detailsPlayerName"), labelWidth.clone(), playerName))
			.child(generateStringRow(t!("vtr2e_detailsConcept"), labelWidth.clone(), concept))
			.child(generateStringRow(t!("vtr2e_detailsMask"), labelWidth.clone(), mask))
			.child(generateStringRow(t!("vtr2e_detailsDirge"), labelWidth.clone(), dirge))
			.child(generateStringRow(t!("vtr2e_detailsClan"), labelWidth.clone(), clan))
			.child(generateStringRow(t!("vtr2e_detailsBloodline"), labelWidth.clone(), bloodline))
			.child(generateStringRow(t!("vtr2e_detailsCovenant"), labelWidth.clone(), covenant))
			.child(generateStringRow(t!("vtr2e_detailsChronicle"), labelWidth.clone(), chronicle));
	}
}

impl Vtr2eDetailsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}

fn generateStringRow(
	labelText: impl Into<String>,
	labelWidth: impl Into<Size>,
	state: impl Into<Writable<String>>
) -> Rect
{
	return rect()
		.content(Content::Flex)
		.cross_align(Alignment::Center)
		.horizontal()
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
