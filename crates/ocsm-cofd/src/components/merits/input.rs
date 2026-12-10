use components::stateful::StatefulTrack;
use data::constants::{BackgroundColor, ButtonBackgroundColor};
use data::enums::DataChannel;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use data::traits::{CharacterSheet, MetadataContainer};
use freya::components::{ContextMenu, ContextMenuViewer, Input, Menu, MenuButton};
use freya::elements::extensions::{BackgroundExt, ChildrenExt, ContainerExt,
	ContainerPositionExt, ContainerSizeExt, ContainerWithContentExt, DecorationExt,
	EventHandlersExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, IntoWritableSetter,
	WritableSetter, WritableUtils, use_side_effect, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Merit;

#[derive(Clone, PartialEq)]
pub struct CofdMeritInput<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
>
{
	index: usize,
	key: DiffKey,
	merits: RadioSliceMut<T, Vec<Merit>, GameSystem>,
	metadata: RadioSliceMut<M, Vec<Merit>, DataChannel>,
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> Component for CofdMeritInput<T, M>
{
	fn render(&self) -> impl IntoElement
	{
		let merit = self.merits.read().get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let description = use_state(|| merit.description.clone()
			.unwrap_or_default());
		let dots = use_state(|| StatefulValue::from(merit.dots));
		let name = use_state(|| merit.name.clone());
		
		let mut contextMenu = use_state(|| false);
		let mut hover = use_state(|| false);
		let mut removeFromMetadata = use_state(|| false);
		let mut saveToMetadata = use_state(|| false);
		
		use_side_effect({
			let index = self.index;
			let mut merits = self.merits.clone();
			move || if let Some((_, m)) = merits.write().iter_mut()
				.enumerate()
				.find(|(i, _)| *i == index)
			{
				let desc = match description.read().is_empty()
				{
					false => Some(description.read().clone()),
					true => None,
				};
				
				m.description = desc;
				m.dots = dots().one;
				m.name = name.read().clone();
			}
		});
		
		use_side_effect({
			let index = self.index;
			let merits = self.merits.clone();
			let mut metadata = self.metadata.clone();
			move || {
				if saveToMetadata()
				{
					if let Some(merit) = merits.read()
						.get(index)
						.cloned()
					{
						if !metadata.read().contains(&merit)
						{
							metadata.write().push(merit);
						}
					}
				}
				
				saveToMetadata.set_if_modified(false);
			}
		});
		
		use_side_effect({
			let index = self.index;
			let merits = self.merits.clone();
			let mut metadata = self.metadata.clone();
			move || {
				if removeFromMetadata()
				{
					if let Some(merit) = merits.read()
						.get(index)
					{
						let found = metadata.read().iter()
							.cloned()
							.enumerate()
							.find(|(_, m)| m == merit);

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
			let merits = self.merits.clone();
			let metadata = self.metadata.clone();
			move || if contextMenu()
			{
				let mut isMetadata = false;
				if let Some(merit) = merits.read()
					.get(index)
				{
					isMetadata = metadata.read().contains(&merit);
				}
				
				ContextMenu::open(generateContextMenu(
					isMetadata,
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
			.margin((0.0, 0.0, 10.0, 0.0))
			.padding(5.0)
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.on_pointer_enter(move |_| hover.set_if_modified(true))
			.on_secondary_down(move |_| contextMenu.set_if_modified(true))
			.on_pointer_leave(move |_| hover.set_if_modified(false))
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(name)
							.placeholder(t!("cofd_meritsName"))
							.width(Size::flex(1.0))
					)
					
					.child(
						StatefulTrack::new(dots)
							.mode(StatefulMode::CircleOne)
							.width(Size::flex(0.2))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("cofd_meritsDescription"))
					.width(Size::flex(1.0))
			)

			.child(ContextMenuViewer::new());
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> KeyExt for CofdMeritInput<T, M>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> CofdMeritInput<T, M>
{
	pub fn new(
		index: impl Into<usize>,
		merits: impl Into<RadioSliceMut<T, Vec<Merit>, GameSystem>>,
		metadata: impl Into<RadioSliceMut<M, Vec<Merit>, DataChannel>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			merits: merits.into(),
			metadata: metadata.into(),
		};
	}
}

fn generateContextMenu(
	isMetadata: impl Into<bool>,
	removeFromMetadata: impl Into<WritableSetter<bool>>,
	saveToMetadata: impl Into<WritableSetter<bool>>,
) -> Menu
{
	let isMetadata = isMetadata.into();
	let mut removeFromMetadata = removeFromMetadata.into_writable_setter();
	let mut saveToMetadata = saveToMetadata.into_writable_setter();
	
	return Menu::new()
		
		.maybe_child((!isMetadata).then(||
			MenuButton::new()
				.on_press(move |_| saveToMetadata.set_if_modified(true))
				.child("Save to Metadata")
		))
		
		.maybe_child(isMetadata.then(||
			MenuButton::new()
				.on_press(move |_| removeFromMetadata.set_if_modified(true))
				.child("Remove from Metadata")
		));
}
