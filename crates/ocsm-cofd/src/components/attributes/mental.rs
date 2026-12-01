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
use crate::data::{CofdAttributes, CofdAttributesMental};

#[derive(Clone, PartialEq)]
pub struct CofdAttributesMentalElement<T: CharacterSheet + PartialEq + 'static>
{
	attributes: RadioSliceMut<T, CofdAttributes, GameSystem>,
	traitMax: u64,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdAttributesMentalElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let intelligence = use_state(|| self.attributes.read().intelligence);
		let wits = use_state(|| self.attributes.read().wits);
		let resolve = use_state(|| self.attributes.read().resolve);
		
		let traitMin = 1u64;
		
		use_side_effect({
			let mut attributes = self.attributes.clone();
			move || attributes.write().updateMental(CofdAttributesMental
			{
				intelligence: intelligence(),
				resolve: resolve(),
				wits: wits(),
			})
		});
		
		return rect()
			.content(Content::Flex)
			.spacing(4.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				DotsRow::new(t!("cofd_intelligence"), intelligence)
					.max(self.traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_wits"), wits)
					.max(self.traitMax)
					.min(traitMin)
			)
			
			.child(
				DotsRow::new(t!("cofd_resolve"), resolve)
					.max(self.traitMax)
					.min(traitMin)
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdAttributesMentalElement<T>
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
