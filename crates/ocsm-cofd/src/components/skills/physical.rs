use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::i18n::t;
use freya::prelude::{ChildrenExt, Color, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, IntoElement, Size, rect, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;

use crate::components::row::DotsRow;
use crate::data::{CofdSkills, CofdSkillsPhysical};

#[derive(Clone, PartialEq)]
pub struct CofdSkillsPhysicalElement<T: CharacterSheet + PartialEq + 'static>
{
	dotColor: Option<Color>,
	dotFill: Option<Color>,
	skills: RadioSliceMut<T, CofdSkills, GameSystem>,
	traitMax: u64,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdSkillsPhysicalElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let athletics = use_state(|| self.skills.read().athletics);
		let brawl = use_state(|| self.skills.read().brawl);
		let drive = use_state(|| self.skills.read().drive);
		let firearms = use_state(|| self.skills.read().firearms);
		let larceny = use_state(|| self.skills.read().larceny);
		let stealth = use_state(|| self.skills.read().stealth);
		let survival = use_state(|| self.skills.read().survival);
		let weaponry = use_state(|| self.skills.read().weaponry);
		
		use_side_effect({
			let mut skills = self.skills.clone();
			move || skills.write().updatePhysical(CofdSkillsPhysical
			{
				athletics: athletics(),
				brawl: brawl(),
				drive: drive(),
				firearms: firearms(),
				larceny: larceny(),
				stealth: stealth(),
				survival: survival(),
				weaponry: weaponry(),
			})
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_athletics"), athletics)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_brawl"), brawl)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_drive"), drive)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_firearms"), firearms)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_larceny"), larceny)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_stealth"), stealth)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_survival"), survival)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			)
			
			.child(
				DotsRow::new(t!("cofd_weaponry"), weaponry)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdSkillsPhysicalElement<T>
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
