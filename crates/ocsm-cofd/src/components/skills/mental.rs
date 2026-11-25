use data::game::GameSystem;
use freya::i18n::t;
use freya::prelude::{ChildrenExt, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, Direction, IntoElement, Size, rect,
	use_side_effect, use_state};
use freya::radio::use_radio;

use crate::components::row::DotsRow;
use crate::data::sheet::CofdSheet;
use crate::data::skills::CofdSkillsMental;

#[derive(Clone, PartialEq)]
pub struct CofdSkillsMentalElement;

impl Component for CofdSkillsMentalElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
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
			.direction(Direction::Vertical)
			.spacing(4.0)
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

impl CofdSkillsMentalElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
