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
use crate::data::attributes::CofdAttributesMental;
use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdAttributesMentalElement;

impl Component for CofdAttributesMentalElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let intelligence = use_state(|| sheet.read().attributes.intelligence);
		let wits = use_state(|| sheet.read().attributes.wits);
		let resolve = use_state(|| sheet.read().attributes.resolve);
		
		let traitMax = sheet.read().traitMax();
		let traitMin = 1u64;
		
		use_side_effect(move || {
			let updated = CofdAttributesMental
			{
				intelligence: intelligence(),
				resolve: resolve(),
				wits: wits(),
			};
			
			sheet.write().attributes.updateMental(updated);
		});
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(4.0)
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_intelligence"), intelligence)
					.max(traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_wits"), wits)
					.max(traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_resolve"), resolve)
					.max(traitMax)
					.min(traitMin)
			);
	}
}

impl CofdAttributesMentalElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
