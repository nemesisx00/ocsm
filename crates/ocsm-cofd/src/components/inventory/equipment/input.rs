use components::input::NumericInput;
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
		
		let cost = use_state(|| equipment.cost as i64);
		let durability = use_state(|| equipment.durability as i64);
		let name = use_state(|| equipment.name.clone());
		let size = use_state(|| equipment.size as i64);
		let structure = use_state(|| equipment.structure as i64);
		
		use_side_effect({
			let index = self.index;
			let mut list = self.list.clone();
			move || {
				if let Some((_, eq)) = list.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					eq.cost = cost() as u64;
					eq.durability = durability() as u64;
					eq.name = name.read().clone();
					eq.size = size() as u64;
					eq.structure = structure() as u64;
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
				NumericInput::new(durability)
					.width(Size::flex(0.25))
			)
			
			.child(
				NumericInput::new(structure)
					.width(Size::flex(0.25))
			)
			
			.child(
				NumericInput::new(size)
					.width(Size::flex(0.25))
			)
			
			.child(
				NumericInput::new(cost)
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
