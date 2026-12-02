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

use crate::data::Vehicle;

#[derive(Clone, PartialEq)]
pub struct CofdVehicleInput<T: CharacterSheet + PartialEq + 'static>
{
	index: usize,
	key: DiffKey,
	list: RadioSliceMut<T, Vec<Vehicle>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdVehicleInput<T>
{
	fn render(&self) -> impl IntoElement
	{
		let vehicle = self.list.read().get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let diceModifier = use_state(|| vehicle.diceModifier);
		let durability = use_state(|| vehicle.durability as i64);
		let name = use_state(|| vehicle.name.clone());
		let size = use_state(|| vehicle.size as i64);
		let speed = use_state(|| vehicle.speed as i64);
		let structure = use_state(|| vehicle.structure as i64);
		
		use_side_effect({
			let index = self.index;
			let mut list = self.list.clone();
			move || {
				if let Some((_, v)) = list.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					v.diceModifier = diceModifier().clone();
					v.durability = durability() as u64;
					v.name = name.read().clone();
					v.size = size() as u64;
					v.speed = speed() as u64;
					v.structure = structure() as u64;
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
					.placeholder(t!("cofd_vehicleName"))
					.width(Size::flex(1.0))
			)
			
			.child(
				NumericInput::new(diceModifier)
					.width(Size::flex(0.3))
			)
			
			.child(
				NumericInput::new(durability)
					.min(0)
					.width(Size::flex(0.25))
			)
			
			.child(
				NumericInput::new(structure)
					.min(0)
					.width(Size::flex(0.25))
			)
			
			.child(
				NumericInput::new(size)
					.min(0)
					.width(Size::flex(0.25))
			)
			
			.child(
				NumericInput::new(speed)
					.min(0)
					.width(Size::flex(0.25))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> KeyExt for CofdVehicleInput<T>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdVehicleInput<T>
{
	pub fn new(
		index: impl Into<usize>,
		vehicle: impl Into<RadioSliceMut<T, Vec<Vehicle>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			list: vehicle.into(),
		};
	}
}
