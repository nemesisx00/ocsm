use components::input::NumericInput;
use components::metadata::MetadataContextMenu;
use data::constants::{BackgroundColor, ButtonBackgroundColor};
use data::enums::DataChannel;
use data::game::GameSystem;
use data::traits::{CharacterSheet, MetadataContainer};
use freya::components::{ContextMenu, ContextMenuViewer, Input};
use freya::elements::extensions::{BackgroundExt, ChildrenExt, ContainerExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, EventHandlersExt,
	KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils,
	use_side_effect, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Equipment;

#[derive(Clone, PartialEq)]
pub struct CofdEquipmentInput<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
>
{
	index: usize,
	key: DiffKey,
	list: RadioSliceMut<T, Vec<Equipment>, GameSystem>,
	metadata: RadioSliceMut<M, Vec<Equipment>, DataChannel>,
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> Component for CofdEquipmentInput<T, M>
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
		
		let mut contextMenu = use_state(|| false);
		let mut hover = use_state(|| false);
		let mut removeFromMetadata = use_state(|| false);
		let mut saveToMetadata = use_state(|| false);
		
		use_side_effect({
			let index = self.index;
			let mut list = self.list.clone();
			move || {
				if let Some((_, item)) = list.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					item.cost = cost() as u64;
					item.durability = durability() as u64;
					item.name = name.read().clone();
					item.size = size() as u64;
					item.structure = structure() as u64;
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
			.background(match hover()
			{
				false => BackgroundColor,
				true => ButtonBackgroundColor,
			})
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
			)
			
			.child(ContextMenuViewer::new());
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> KeyExt for CofdEquipmentInput<T, M>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> CofdEquipmentInput<T, M>
{
	pub fn new(
		index: impl Into<usize>,
		equipment: impl Into<RadioSliceMut<T, Vec<Equipment>, GameSystem>>,
		metadata: impl Into<RadioSliceMut<M, Vec<Equipment>, DataChannel>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			list: equipment.into(),
			metadata: metadata.into(),
		};
	}
}
