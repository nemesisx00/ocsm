use cofd::components::DotsRow;
use cofd::data::CofdSkillsMental;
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
pub struct Vtr2eSkillsMentalElement;

impl Component for Vtr2eSkillsMentalElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let academics = use_state(|| sheet.read().skills.academics);
		let computer = use_state(|| sheet.read().skills.computer);
		let crafts = use_state(|| sheet.read().skills.crafts);
		let investigation = use_state(|| sheet.read().skills.investigation);
		let medicine = use_state(|| sheet.read().skills.medicine);
		let occult = use_state(|| sheet.read().skills.occult);
		let politics = use_state(|| sheet.read().skills.politics);
		let science = use_state(|| sheet.read().skills.science);
		
		let traitMax = sheet.read().traitMax();
		
		use_side_effect(move || {
			let updated = CofdSkillsMental
			{
				academics: academics(),
				computer: computer(),
				crafts: crafts(),
				investigation: investigation(),
				medicine: medicine(),
				occult: occult(),
				politics: politics(),
				science: science(),
			};
			
			sheet.write().skills.updateMental(updated);
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_academics"), academics)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_computer"), computer)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_crafts"), crafts)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_investigation"), investigation)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_medicine"), medicine)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_occult"), occult)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_politics"), politics)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_science"), science)
					.max(traitMax)
			);
	}
}

impl Vtr2eSkillsMentalElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
