use data::game::GameSystem;
use freya::prelude::{ChildrenExt, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, Direction, IntoElement, Size, rect,
	use_side_effect, use_state};
use freya::radio::use_radio;

use crate::components::row::DotsRow;
use crate::data::sheet::CofdSheet;
use crate::data::skills::CofdSkillsPhysical;

#[derive(Clone, PartialEq)]
pub struct CofdSkillsPhysicalElement;

impl Component for CofdSkillsPhysicalElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let athletics = use_state(|| sheet.read().skills.athletics);
		let brawl = use_state(|| sheet.read().skills.brawl);
		let drive = use_state(|| sheet.read().skills.drive);
		let firearms = use_state(|| sheet.read().skills.firearms);
		let larceny = use_state(|| sheet.read().skills.larceny);
		let stealth = use_state(|| sheet.read().skills.stealth);
		let survival = use_state(|| sheet.read().skills.survival);
		let weaponry = use_state(|| sheet.read().skills.weaponry);

		let traitMax = sheet.read().traitMax();
		
		use_side_effect(move || {
			let updated = CofdSkillsPhysical
			{
				athletics: athletics(),
				brawl: brawl(),
				drive: drive(),
				firearms: firearms(),
				larceny: larceny(),
				stealth: stealth(),
				survival: survival(),
				weaponry: weaponry(),
			};
			
			sheet.write().skills.updatePhysical(updated);
		});
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(4.0)
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new("Athletics", athletics)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Brawl", brawl)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Drive", drive)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Firearms", firearms)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Larceny", larceny)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Stealth", stealth)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Survival", survival)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new("Weaponry", weaponry)
					.max(traitMax)
			);
	}
}

impl CofdSkillsPhysicalElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
