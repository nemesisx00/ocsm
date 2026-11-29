use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, TextAlign};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::components::attributes::{Vtr2eAttributesMentalElement,
	Vtr2eAttributesPhysicalElement, Vtr2eAttributesSocialElement};
use crate::components::skills::{Vtr2eSkillsMentalElement,
	Vtr2eSkillsPhysicalElement, Vtr2eSkillsSocialElement};
use crate::components::traits::Vtr2eTrackersElement;

#[derive(Clone, PartialEq)]
pub struct Vtr2eTraitsElement;

impl Component for Vtr2eTraitsElement
{
	fn render(&self) -> impl IntoElement
	{
		let attributes = generateAttributes();
		let skills = generateSkills();
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::SpaceEvenly)
			.spacing(10.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(Vtr2eTrackersElement::new())
			.children(attributes)
			.children(skills);
	}
}

impl Vtr2eTraitsElement
{
	pub fn new() -> Self
	{
		return Self;
	}
}

fn generateAttributes() -> Vec<Rect>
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
			
			.child(Vtr2eAttributesMentalElement::new())
			.child(Vtr2eAttributesPhysicalElement::new())
			.child(Vtr2eAttributesSocialElement::new())
	];
}

fn generateSkills() -> Vec<Rect>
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
			
			.child(Vtr2eSkillsMentalElement::new())
			.child(Vtr2eSkillsPhysicalElement::new())
			.child(Vtr2eSkillsSocialElement::new())
	];
}

