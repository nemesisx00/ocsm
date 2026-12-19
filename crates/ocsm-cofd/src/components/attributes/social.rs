use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Color, Component, IntoElement, use_side_effect, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::components::row::DotsRow;
use crate::data::{CofdAttributes, CofdAttributesSocial};

#[derive(Clone, PartialEq)]
pub struct CofdAttributesSocialElement<T: CharacterSheet + PartialEq + 'static>
{
	attributes: RadioSliceMut<T, CofdAttributes, GameSystem>,
	dotColor: Option<Color>,
	dotFill: Option<Color>,
	traitMax: u64,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdAttributesSocialElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let composure = use_state(|| self.attributes.read().intelligence);
		let manipulation = use_state(|| self.attributes.read().wits);
		let presence = use_state(|| self.attributes.read().resolve);
		
		let traitMin = 1u64;
		
		use_side_effect({
			let mut attributes = self.attributes.clone();
			move || attributes.write().updateSocial(CofdAttributesSocial
			{
				composure: composure(),
				manipulation: presence(),
				presence: manipulation(),
			})
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_presence"), presence)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_manipulation"), manipulation)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_composure"), composure)
					.color(self.dotColor)
					.fill(self.dotFill)
					.max(self.traitMax)
					.min(traitMin)
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdAttributesSocialElement<T>
{
	pub fn new(
		attributes: impl Into<RadioSliceMut<T, CofdAttributes, GameSystem>>,
		traitMax: impl Into<u64>,
	) -> Self
	{
		return Self
		{
			attributes: attributes.into(),
			dotColor: None,
			dotFill: None,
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
