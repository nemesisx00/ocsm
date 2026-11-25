use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::components::row::DotsRow;
use crate::data::attributes::CofdAttributesPhysical;
use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdAttributesPhysicalElement;

impl Component for CofdAttributesPhysicalElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);

		let dexterity = use_state(|| sheet.read().attributes.dexterity);
		let stamina = use_state(|| sheet.read().attributes.stamina);
		let strength = use_state(|| sheet.read().attributes.strength);
		
		let traitMax = sheet.read().traitMax();
		let traitMin = 1u64;
		
		use_side_effect(move || {
			let updated = CofdAttributesPhysical
			{
				dexterity: dexterity(),
				stamina: stamina(),
				strength: strength(),
			};
			
			sheet.write().attributes.updatePhysical(updated);
		});
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(4.0)
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_strength"), strength)
					.max(traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_dexterity"), dexterity)
					.max(traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_stamina"), stamina)
					.max(traitMax)
					.min(traitMin)
			);
	}
}

impl CofdAttributesPhysicalElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
