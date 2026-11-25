use freya::elements::extensions::TextStyleExt;
use freya::elements::label::label;
use freya::elements::rect::Rect;
use freya::i18n::t;
use freya::prelude::{Alignment, ChildrenExt, Component, ContainerSizeExt,
	ContainerWithContentExt, Content, Direction, IntoElement, Size, TextAlign,
	rect};

use crate::components::attributes::{CofdAttributesMentalElement,
	CofdAttributesPhysicalElement, CofdAttributesSocialElement};
use crate::components::skills::{CofdSkillsMentalElement,
	CofdSkillsPhysicalElement, CofdSkillsSocialElement};
use crate::components::traits::trackers::CofdTrackersElement;

#[derive(Clone, PartialEq)]
pub struct CofdTraitsElement;

impl Component for CofdTraitsElement
{
	fn render(&self) -> impl IntoElement
	{
		let attributes = self.generateAttributes();
		let skills = self.generateSkills();
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.spacing(10.0)
			.width(Size::flex(1.0))
			
			.child(CofdTrackersElement::new())
			.children(attributes)
			.children(skills);
	}
}

impl CofdTraitsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
	
	fn generateAttributes(&self) -> Vec<Rect>
	{
		return vec![
			rect()
				.content(Content::Flex)
				.direction(Direction::Horizontal)
				.main_align(Alignment::Center)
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
				.direction(Direction::Horizontal)
				.main_align(Alignment::Center)
				.width(Size::flex(1.0))
				
				.child(CofdAttributesMentalElement::new())
				.child(CofdAttributesPhysicalElement::new())
				.child(CofdAttributesSocialElement::new())
		];
	}
	
	fn generateSkills(&self) -> Vec<Rect>
	{
		return vec![
			rect()
				.content(Content::Flex)
				.direction(Direction::Horizontal)
				.main_align(Alignment::Center)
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
				.direction(Direction::Horizontal)
				.main_align(Alignment::Center)
				.width(Size::flex(1.0))
				
				.child(CofdSkillsMentalElement::new())
				.child(CofdSkillsPhysicalElement::new())
				.child(CofdSkillsSocialElement::new())
		];
	}
}
