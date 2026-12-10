use components::input::NumericInput;
use components::metadata::MetadataContextMenu;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::traits::{CharacterSheet, MetadataContainer};
use freya::components::{ContextMenu, ContextMenuViewer, Input};
use freya::elements::extensions::{ChildrenExt, ContainerExt, ContainerSizeExt,
	ContainerWithContentExt, DecorationExt, EventHandlersExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils,
	use_side_effect, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Vehicle;

#[derive(Clone, PartialEq)]
pub struct CofdVehicleInput<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
>
{
	index: usize,
	key: DiffKey,
	list: RadioSliceMut<T, Vec<Vehicle>, GameSystem>,
	metadata: RadioSliceMut<M, Vec<Vehicle>, DataChannel>,
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> Component for CofdVehicleInput<T, M>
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
		
		let mut contextMenu = use_state(|| false);
		let mut hover = use_state(|| false);
		let mut removeFromMetadata = use_state(|| false);
		let mut saveToMetadata = use_state(|| false);
		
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
		
		use_side_effect({
			let index = self.index;
			let list = self.list.clone();
			let mut metadata = self.metadata.clone();
			move || {
				if saveToMetadata()
				{
					if let Some(item) = list.read()
						.get(index)
						.cloned()
					{
						if !metadata.read().contains(&item)
						{
							metadata.write().push(item);
						}
					}
				}
				
				saveToMetadata.set_if_modified(false);
			}
		});
		
		use_side_effect({
			let index = self.index;
			let list = self.list.clone();
			let mut metadata = self.metadata.clone();
			move || {
				if removeFromMetadata()
				{
					if let Some(item) = list.read()
						.get(index)
					{
						let found = metadata.read().iter()
							.cloned()
							.enumerate()
							.find(|(_, m)| m == item);

						if let Some((i, _)) = found
						{
							metadata.write().remove(i);
						}
					}
				}
				
				removeFromMetadata.set_if_modified(false);
			}
		});
		
		use_side_effect({
			let index = self.index;
			let list = self.list.clone();
			let metadata = self.metadata.clone();
			move || if contextMenu()
			{
				let mut isAlreadyMetadata = false;
				if let Some(item) = list.read()
					.get(index)
				{
					isAlreadyMetadata = metadata.read().contains(&item);
				}
				
				ContextMenu::open(MetadataContextMenu::generate(
					isAlreadyMetadata,
					removeFromMetadata,
					saveToMetadata,
				));
				
				contextMenu.set_if_modified(false);
			}
		});
		
		return rect()
			.content(Content::Flex)
			.corner_radius(5.0)
			.cross_align(Alignment::Center)
			.horizontal()
			.padding(5.0)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.on_pointer_enter(move |_| hover.set_if_modified(true))
			.on_secondary_down(move |_| contextMenu.set_if_modified(true))
			.on_pointer_leave(move |_| hover.set_if_modified(false))
			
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
			)
			
			.child(ContextMenuViewer::new());
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> KeyExt for CofdVehicleInput<T, M>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> CofdVehicleInput<T, M>
{
	pub fn new(
		index: impl Into<usize>,
		vehicle: impl Into<RadioSliceMut<T, Vec<Vehicle>, GameSystem>>,
		metadata: impl Into<RadioSliceMut<M, Vec<Vehicle>, DataChannel>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			list: vehicle.into(),
			metadata: metadata.into(),
		};
	}
}
