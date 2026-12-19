use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::TextStyleExt;
use freya::elements::label::label;
use freya::elements::rect::Rect;
use freya::i18n::t;
use freya::prelude::{ChildrenExt, Color, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, Element, IntoElement, Size, TextAlign,
	rect};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;

use crate::components::attributes::{CofdAttributesMentalElement,
	CofdAttributesPhysicalElement, CofdAttributesSocialElement};
use crate::components::skills::{CofdSkillsMentalElement,
	CofdSkillsPhysicalElement, CofdSkillsSocialElement};
use crate::data::{CofdAttributes, CofdSkills};

#[derive(Clone, PartialEq)]
pub struct CofdTraitsElement<T: CharacterSheet + PartialEq + 'static>
{
	attributes: RadioSliceMut<T, CofdAttributes, GameSystem>,
	dotColor: Option<Color>,
	dotFill: Option<Color>,
	skills: RadioSliceMut<T, CofdSkills, GameSystem>,
	traitMax: u64,
	trackElement: Element,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdTraitsElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let attributes = self.generateAttributes();
		let skills = self.generateSkills();
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::SpaceEvenly)
			.spacing(10.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(self.trackElement.clone())
			.children(attributes)
			.children(skills);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdTraitsElement<T>
{
	pub fn new(
		attributes: impl Into<RadioSliceMut<T, CofdAttributes, GameSystem>>,
		skills: impl Into<RadioSliceMut<T, CofdSkills, GameSystem>>,
		trackElement: impl IntoElement,
		traitMax: impl Into<u64>,
	) -> Self
	{
		return Self
		{
			attributes: attributes.into(),
			dotColor: None,
			dotFill: None,
			skills: skills.into(),
			trackElement: trackElement.into_element(),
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
	
	fn generateAttributes(&self) -> Vec<Rect>
	{
		return vec![
			rect()
				.content(Content::Flex)
				.horizontal()
				.main_align(Alignment::SpaceBetween)
				.width(Size::flex(1.0))
				
				.child(
					label()
						.text(t!("cofd_traitsMental"))
						.text_align(TextAlign::Center)
						.width(Size::flex(1.0))
				)
				
				.child(
					label()
						.text(t!("cofd_traitsPhysical"))
						.text_align(TextAlign::Center)
						.width(Size::flex(1.0))
				)
				
				.child(
					label()
						.text(t!("cofd_traitsSocial"))
						.text_align(TextAlign::Center)
						.width(Size::flex(1.0))
				),
			
			rect()
				.content(Content::Flex)
				.horizontal()
				.main_align(Alignment::SpaceEvenly)
				.width(Size::flex(1.0))
				
				.child(
					CofdAttributesMentalElement::new(self.attributes.clone(), self.traitMax)
						.dotColor(self.dotColor)
						.dotFill(self.dotFill)
				)
				
				.child(
					CofdAttributesPhysicalElement::new(self.attributes.clone(), self.traitMax)
						.dotColor(self.dotColor)
						.dotFill(self.dotFill)
				)
				
				.child(
					CofdAttributesSocialElement::new(self.attributes.clone(), self.traitMax)
						.dotColor(self.dotColor)
						.dotFill(self.dotFill)
				)
		];
	}
	
	fn generateSkills(&self) -> Vec<Rect>
	{
		return vec![
			rect()
				.content(Content::Flex)
				.horizontal()
				.main_align(Alignment::SpaceEvenly)
				.width(Size::flex(1.0))
				
				.child(
					label()
						.font_size(10.0)
						.text(t!("cofd_traitsUnskilledMental"))
						.text_align(TextAlign::Center)
						.width(Size::flex(1.0))
				)
				
				.child(
					label()
						.font_size(10.0)
						.text(t!("cofd_traitsUnskilled"))
						.text_align(TextAlign::Center)
						.width(Size::flex(1.0))
				)
				
				.child(
					label()
						.font_size(10.0)
						.text(t!("cofd_traitsUnskilled"))
						.text_align(TextAlign::Center)
						.width(Size::flex(1.0))
				),
			
			rect()
				.content(Content::Flex)
				.horizontal()
				.main_align(Alignment::SpaceEvenly)
				.width(Size::flex(1.0))
				
				.child(
					CofdSkillsMentalElement::new(self.skills.clone(), self.traitMax)
						.dotColor(self.dotColor)
						.dotFill(self.dotFill)
				)
				
				.child(
					CofdSkillsPhysicalElement::new(self.skills.clone(), self.traitMax)
						.dotColor(self.dotColor)
						.dotFill(self.dotFill)
				)
				
				.child(
					CofdSkillsSocialElement::new(self.skills.clone(), self.traitMax)
						.dotColor(self.dotColor)
						.dotFill(self.dotFill)
				)
		];
	}
}
