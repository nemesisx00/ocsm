use data::game::GameSystem;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::items::Equipment;
use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdEquipmentInput
{
	index: usize,
	key: DiffKey,
}

impl Component for CofdEquipmentInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let equipment = sheet.read().equipment.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let cost = use_state(|| equipment.cost.clone());
		let durability = use_state(|| equipment.durability.clone());
		let name = use_state(|| equipment.name.clone());
		let size = use_state(|| equipment.size.clone());
		let structure = use_state(|| equipment.structure.clone());
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some((_, eq)) = sheet.write().equipment.iter_mut()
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
			.direction(Direction::Horizontal)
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

impl KeyExt for CofdEquipmentInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CofdEquipmentInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
		};
	}
}
