use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::i18n::t;
use freya::prelude::{ChildrenExt, Color, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, IntoElement, Size, rect, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;

use crate::components::row::DotsRow;
use crate::data::{CofdSkills, CofdSkillsSocial};

#[derive(Clone, PartialEq)]
pub struct CofdSkillsSocialElement<T: CharacterSheet + PartialEq + 'static>
{
	dotColor: Option<Color>,
	dotFill: Option<Color>,
	skills: RadioSliceMut<T, CofdSkills, GameSystem>,
	traitMax: u64,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdSkillsSocialElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let animalKen = use_state(|| self.skills.read().animalKen);
		let empathy = use_state(|| self.skills.read().empathy);
		let expression = use_state(|| self.skills.read().expression);
		let intimidation = use_state(|| self.skills.read().intimidation);
		let persuasion = use_state(|| self.skills.read().persuasion);
		let socialize = use_state(|| self.skills.read().socialize);
		let streetwise = use_state(|| self.skills.read().streetwise);
		let subterfuge = use_state(|| self.skills.read().subterfuge);
		
		use_side_effect({
			let mut skills = self.skills.clone();
			move || skills.write().updateSocial(CofdSkillsSocial
			{
				animalKen: animalKen(),
				empathy: empathy(),
				expression: expression(),
				intimidation: intimidation(),
				persuasion: persuasion(),
				socialize: socialize(),
				streetwise: streetwise(),
				subterfuge: subterfuge(),
			})
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_animalKen"), animalKen)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_empathy"), empathy)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_expression"), expression)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_intimidation"), intimidation)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_persuasion"), persuasion)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_socialize"), socialize)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_streetwise"), streetwise)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_subterfuge"), subterfuge)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdSkillsSocialElement<T>
{
	pub fn new(
		skills: impl Into<RadioSliceMut<T, CofdSkills, GameSystem>>,
		traitMax: impl Into<u64>,
	) -> Self
	{
		return Self
		{
			dotColor: None,
			dotFill: None,
			skills: skills.into(),
			traitMax: traitMax.into(),
		};
	}
	
	pub fn dotColor(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.dotColor = value.into();
		return self;
	}
	
	pub fn dotFill(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.dotFill = value.into();
		return self;
	}
}
