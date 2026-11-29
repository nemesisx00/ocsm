use cofd::components::DotsRow;
use cofd::data::CofdSkillsSocial;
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
pub struct Vtr2eSkillsSocialElement;

impl Component for Vtr2eSkillsSocialElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let animalKen = use_state(|| sheet.read().skills.animalKen);
		let empathy = use_state(|| sheet.read().skills.empathy);
		let expression = use_state(|| sheet.read().skills.expression);
		let intimidation = use_state(|| sheet.read().skills.intimidation);
		let persuasion = use_state(|| sheet.read().skills.persuasion);
		let socialize = use_state(|| sheet.read().skills.socialize);
		let streetwise = use_state(|| sheet.read().skills.streetwise);
		let subterfuge = use_state(|| sheet.read().skills.subterfuge);
		
		let traitMax = sheet.read().traitMax();
		
		use_side_effect(move || {
			let updated = CofdSkillsSocial
			{
				animalKen: animalKen(),
				empathy: empathy(),
				expression: expression(),
				intimidation: intimidation(),
				persuasion: persuasion(),
				socialize: socialize(),
				streetwise: streetwise(),
				subterfuge: subterfuge(),
			};
			
			sheet.write().skills.updateSocial(updated);
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_animalKen"), animalKen)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_empathy"), empathy)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_expression"), expression)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_intimidation"), intimidation)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_persuasion"), persuasion)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_socialize"), socialize)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_streetwise"), streetwise)
					.max(traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_subterfuge"), subterfuge)
					.max(traitMax)
			);
	}
}

impl Vtr2eSkillsSocialElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
