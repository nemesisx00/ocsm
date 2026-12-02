use components::buttons::IconButton;
use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement, TextAlign};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Equipment;
use super::input::CofdEquipmentInput;

#[derive(Clone, PartialEq)]
pub struct CofdEquipmentElement<T: CharacterSheet + PartialEq + 'static>
{
	list: RadioSliceMut<T, Vec<Equipment>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdEquipmentElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let list = self.list.read()
			.clone()
			.into_iter()
			.enumerate();
		
		return rect()
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(t!("cofd_equipmentLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut list = self.list.clone();
								move |_| list.write().push(Default::default())
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut list = self.list.clone();
								move |_| _ = list.write().pop()
							})
					)
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.text(t!("cofd_equipmentName"))
							.text_align(TextAlign::Center)
							.width(Size::flex(1.0))
					)
					
					.child(
						label()
							.text(t!("cofd_equipmentDurability"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.25))
					)
					
					.child(
						label()
							.text(t!("cofd_equipmentStructure"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.25))
					)
					
					.child(
						label()
							.text(t!("cofd_equipmentSize"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.25))
					)
					
					.child(
						label()
							.text(t!("cofd_equipmentCost"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.25))
					)
			)
			
			.children(list
				.map(|(i, _)| CofdEquipmentInput::new(i, self.list.clone()).key(i))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdEquipmentElement<T>
{
	pub fn new(
		equipment: impl Into<RadioSliceMut<T, Vec<Equipment>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			list: equipment.into(),
		};
	}
}
