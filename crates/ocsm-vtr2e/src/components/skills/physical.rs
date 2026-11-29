use cofd::components::DotsRow;
use cofd::data::CofdSkillsPhysical;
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
pub struct Vtr2eSkillsPhysicalElement;

impl Component for Vtr2eSkillsPhysicalElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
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
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_athletics"), athletics)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_brawl"), brawl)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_drive"), drive)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_firearms"), firearms)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_larceny"), larceny)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_stealth"), stealth)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_survival"), survival)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_weaponry"), weaponry)
					.max(traitMax)
			);
	}
}

impl Vtr2eSkillsPhysicalElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
