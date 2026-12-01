use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Equipment;

#[derive(Clone, PartialEq)]
pub struct CofdEquipmentInput<T: CharacterSheet + PartialEq + 'static>
{
	index: usize,
	key: DiffKey,
	list: RadioSliceMut<T, Vec<Equipment>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdEquipmentInput<T>
{
	fn render(&self) -> impl IntoElement
	{
		let equipment = self.list.read().get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let cost = use_state(|| equipment.cost.clone());
		let durability = use_state(|| equipment.durability.clone());
		let name = use_state(|| equipment.name.clone());
		let size = use_state(|| equipment.size.clone());
		let structure = use_state(|| equipment.structure.clone());
		
		use_side_effect({
			let index = self.index;
			let mut list = self.list.clone();
			move || {
				if let Some((_, eq)) = list.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					eq.update(&Equipment
					{
						cost: cost.read().clone(),
						durability: durability.read().clone(),
						name: name.read().clone(),
						size: size.read().clone(),
						structure: structure.read().clone(),
					});
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.horizontal()
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				Input::new(name)
					.placeholder(t!("cofd_equipmentName"))
					.width(Size::flex(1.0))
			)
			
			.child(
				Input::new(durability)
					.placeholder(t!("cofd_equipmentDurability"))
					.width(Size::flex(0.25))
			)
			
			.child(
				Input::new(structure)
					.placeholder(t!("cofd_equipmentStructure"))
					.width(Size::flex(0.25))
			)
			
			.child(
				Input::new(size)
					.placeholder(t!("cofd_equipmentSize"))
					.width(Size::flex(0.25))
			)
			
			.child(
				Input::new(cost)
					.placeholder(t!("cofd_equipmentCost"))
					.width(Size::flex(0.25))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> KeyExt for CofdEquipmentInput<T>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdEquipmentInput<T>
{
	pub fn new(
		index: impl Into<usize>,
		equipment: impl Into<RadioSliceMut<T, Vec<Equipment>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			list: equipment.into(),
		};
	}
}
