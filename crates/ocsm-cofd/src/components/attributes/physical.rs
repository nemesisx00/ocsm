use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, use_side_effect, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::components::row::DotsRow;
use crate::data::{CofdAttributes, CofdAttributesPhysical};

#[derive(Clone, PartialEq)]
pub struct CofdAttributesPhysicalElement<T: CharacterSheet + PartialEq + 'static>
{
	attributes: RadioSliceMut<T, CofdAttributes, GameSystem>,
	traitMax: u64,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdAttributesPhysicalElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let dexterity = use_state(|| self.attributes.read().dexterity);
		let stamina = use_state(|| self.attributes.read().stamina);
		let strength = use_state(|| self.attributes.read().strength);
		
		let traitMin = 1u64;
		
		use_side_effect({
			let mut attributes = self.attributes.clone();
			move || attributes.write().updatePhysical(CofdAttributesPhysical
			{
				dexterity: dexterity(),
				stamina: stamina(),
				strength: strength(),
			})
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_strength"), strength)
					.max(self.traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_dexterity"), dexterity)
					.max(self.traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_stamina"), stamina)
					.max(self.traitMax)
					.min(traitMin)
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdAttributesPhysicalElement<T>
{
	pub fn new(
		attributes: impl Into<RadioSliceMut<T, CofdAttributes, GameSystem>>,
		traitMax: impl Into<u64>,
	) -> Self
	{
		return Self
		{
			attributes: attributes.into(),
			traitMax: traitMax.into(),
		};
	}
}
