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

use crate::data::Weapon;

#[derive(Clone, PartialEq)]
pub struct CofdWeaponInput<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
>
{
	index: usize,
	key: DiffKey,
	list: RadioSliceMut<T, Vec<Weapon>, GameSystem>,
	metadata: RadioSliceMut<M, Vec<Weapon>, DataChannel>,
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> Component for CofdWeaponInput<T, M>
{
	fn render(&self) -> impl IntoElement
	{
		let weapon = self.list.read().get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let clip = use_state(|| weapon.clip.clone());
		let damage = use_state(|| weapon.damage as i64);
		let initiative = use_state(|| weapon.initiative);
		let name = use_state(|| weapon.name.clone());
		let range = use_state(|| weapon.range.clone());
		let size = use_state(|| weapon.size as i64);
		let strength = use_state(|| weapon.strength as i64);
		
		let mut contextMenu = use_state(|| false);
		let mut hover = use_state(|| false);
		let mut removeFromMetadata = use_state(|| false);
		let mut saveToMetadata = use_state(|| false);
		
		use_side_effect({
			let index = self.index;
			let mut list = self.list.clone();
			move || {
				if let Some((_, wep)) = list.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					wep.clip = clip.read().clone();
					wep.damage = damage() as u64;
					wep.name = name.read().clone();
					wep.initiative = initiative();
					wep.range = range.read().clone();
					wep.size = size() as u64;
					wep.strength = strength() as u64;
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
					.placeholder(t!("cofd_weaponsName"))
					.width(Size::flex(1.0))
			)
			
			.child(
				NumericInput::new(damage)
					.min(0)
					.width(Size::flex(0.19))
			)
			
			.child(
				Input::new(range)
					.placeholder(t!("cofd_weaponsRange"))
					.width(Size::flex(0.18))
			)
			
			.child(
				Input::new(clip)
					.placeholder(t!("cofd_weaponsClip"))
					.width(Size::flex(0.12))
			)
			
			.child(
				NumericInput::new(initiative)
					.width(Size::flex(0.18))
			)
			
			.child(
				NumericInput::new(strength)
					.min(0)
					.width(Size::flex(0.18))
			)
			
			.child(
				NumericInput::new(size)
					.min(0)
					.width(Size::flex(0.12))
			)
			
			.child(ContextMenuViewer::new());
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> KeyExt for CofdWeaponInput<T, M>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> CofdWeaponInput<T, M>
{
	pub fn new(
		index: impl Into<usize>,
		weapons: impl Into<RadioSliceMut<T, Vec<Weapon>, GameSystem>>,
		metadata: impl Into<RadioSliceMut<M, Vec<Weapon>, DataChannel>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			list: weapons.into(),
			metadata: metadata.into(),
		};
	}
}
