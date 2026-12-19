use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::i18n::t;
use freya::prelude::{ChildrenExt, Color, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, IntoElement, Size, rect, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;

use crate::components::row::DotsRow;
use crate::data::{CofdSkills, CofdSkillsMental};

#[derive(Clone, PartialEq)]
pub struct CofdSkillsMentalElement<T: CharacterSheet + PartialEq + 'static>
{
	dotColor: Option<Color>,
	dotFill: Option<Color>,
	skills: RadioSliceMut<T, CofdSkills, GameSystem>,
	traitMax: u64,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdSkillsMentalElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let academics = use_state(|| self.skills.read().academics);
		let computer = use_state(|| self.skills.read().computer);
		let crafts = use_state(|| self.skills.read().crafts);
		let investigation = use_state(|| self.skills.read().investigation);
		let medicine = use_state(|| self.skills.read().medicine);
		let occult = use_state(|| self.skills.read().occult);
		let politics = use_state(|| self.skills.read().politics);
		let science = use_state(|| self.skills.read().science);
		
		use_side_effect({
			let mut skills = self.skills.clone();
			move || skills.write().updateMental(CofdSkillsMental
			{
				academics: academics(),
				computer: computer(),
				crafts: crafts(),
				investigation: investigation(),
				medicine: medicine(),
				occult: occult(),
				politics: politics(),
				science: science(),
			})
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_academics"), academics)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_computer"), computer)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_crafts"), crafts)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_investigation"), investigation)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_medicine"), medicine)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_occult"), occult)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_politics"), politics)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_science"), science)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdSkillsMentalElement<T>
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
