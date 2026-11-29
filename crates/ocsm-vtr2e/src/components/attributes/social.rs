use cofd::components::DotsRow;
use cofd::data::CofdAttributesSocial;
use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct Vtr2eAttributesSocialElement;

impl Component for Vtr2eAttributesSocialElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);

		let composure = use_state(|| sheet.read().attributes.intelligence);
		let manipulation = use_state(|| sheet.read().attributes.wits);
		let presence = use_state(|| sheet.read().attributes.resolve);
		
		let traitMax = sheet.read().traitMax();
		let traitMin = 1u64;
		
		use_side_effect(move || {
			let updated = CofdAttributesSocial
			{
				composure: composure(),
				manipulation: presence(),
				presence: manipulation(),
			};
			
			sheet.write().attributes.updateSocial(updated);
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_presence"), presence)
					.max(traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_manipulation"), manipulation)
					.max(traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_composure"), composure)
					.max(traitMax)
					.min(traitMin)
			);
	}
}

impl Vtr2eAttributesSocialElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
