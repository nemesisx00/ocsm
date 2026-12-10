use cofd::data::CofdAction;
use components::metadata::MetadataContextMenu;
use data::constants::{BackgroundColor, ButtonBackgroundColor};
use data::enums::DataChannel;
use data::game::GameSystem;
use freya::components::{ContextMenu, ContextMenuViewer, Input, MenuItem,
	ScrollView, Select, SelectThemePartialExt};
use freya::elements::extensions::{BackgroundExt, ChildrenExt, ContainerExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, EventHandlersExt,
	KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils, use_hook,
	use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::content::Content;
use freya::torin::size::Size;
use strum::IntoEnumIterator;

use crate::data::Vtr2eSheet;
use crate::metadata::Vtr2eMetadata;
use super::required::RequiredDisciplinesElement;

#[derive(Clone, PartialEq)]
pub struct Vtr2eDevotionInput
{
	index: usize,
	key: DiffKey,
}

impl Component for Vtr2eDevotionInput
{
	fn render(&self) -> impl IntoElement
	{
		let metadata = use_radio::<Vtr2eMetadata, DataChannel>(DataChannel::Metadata);
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let devotion = sheet.read().devotions.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let mut action = use_state(|| devotion.action);
		let cost = use_state(|| devotion.cost.clone());
		let description = use_state(|| devotion.description.clone());
		let dicePool = use_state(|| devotion.dicePool.clone());
		let disciplines = use_state(|| devotion.disciplines.clone());
		let name = use_state(|| devotion.name.clone());
		let result = use_state(|| devotion.result.clone());
		
		let actionNames = use_hook(|| CofdAction::iter()
			.map(|an| an.as_ref().to_string())
			.collect::<Vec<String>>());
		
		let mut selected = use_state(|| match actionNames.iter()
			.enumerate()
			.find(|(_, dn)| dn == &action().as_ref())
		{
			None => 0,
			Some((i, _)) => i,
		});
		
		let mut contextMenu = use_state(|| false);
		let mut hover = use_state(|| false);
		let mut updateMetadata = use_state(|| false);
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some(devotion) = sheet.write().devotions.get_mut(index)
				{
					devotion.action = action();
					devotion.cost = cost.read().clone();
					devotion.description = description.read().clone();
					devotion.dicePool = dicePool.read().clone();
					devotion.disciplines = disciplines.read().clone();
					devotion.name = name.read().clone();
					devotion.result = result.read().clone();
				}
			}
		});
		
		use_side_effect({
			let index = self.index;
			let mut metadata = metadata.clone();
			let sheet = sheet.clone();
			move || {
				if updateMetadata()
				{
					let mut isAlreadyMetadata = false;
					if let Some(item) = sheet.read().devotions
						.get(index)
					{
						isAlreadyMetadata = metadata.read().devotions.contains(&item);
					}
					
					if isAlreadyMetadata
					{
						let found = metadata.read().devotions.iter()
							.cloned()
							.enumerate()
							.find(|(_, d)| d == &devotion);
						
						if let Some((i, _)) = found
						{
							metadata.write().devotions.remove(i);
						}
					}
					else
					{
						if let Some(item) = sheet.read().devotions.get(index)
						{
							metadata.write().devotions.push(item.clone());
						}
					}
				}
				
				updateMetadata.set_if_modified(false);
			}
		});
		
		use_side_effect({
			let index = self.index;
			let metadata = metadata.clone();
			let sheet = sheet.clone();
			move || if contextMenu()
			{
				let mut isAlreadyMetadata = false;
				if let Some(item) = sheet.read().devotions
					.get(index)
				{
					isAlreadyMetadata = metadata.read().devotions.contains(&item);
				}
				
				ContextMenu::open(MetadataContextMenu::generate(
					isAlreadyMetadata,
					updateMetadata,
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
			.vertical()
			.padding(5.0)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.on_pointer_enter(move |_| hover.set_if_modified(true))
			.on_secondary_down(move |_| contextMenu.set_if_modified(true))
			.on_pointer_leave(move |_| hover.set_if_modified(false))
			
			.child(
				rect()
					.content(Content::Flex)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(name)
							.placeholder(t!("vtr2e_devotionName"))
							.width(Size::flex(1.0))
					)
					
					.child(
						Select::new()
							.selected_item(actionNames.get(selected()).cloned().unwrap_or_default())
							.width(Size::px(150.0))
							
							.child(
								ScrollView::new()
									.height(Size::px(175.0))
									.width(Size::px(150.0))
									
									.children(actionNames.iter().cloned().enumerate().map(|(i, an)| {
										MenuItem::new()
											.selected(selected() == i)
											.on_press({
												let theDisciplineName = an.clone();
												move |_| {
													selected.set(i);
													if let Some(newAction) = CofdAction::iter()
														.find(|v| v.as_ref() == &theDisciplineName)
													{
														action.set(newAction);
													}
												}
											})
											
											.child(an)
									})
							)
					))
					
					.child(
						Input::new(cost)
							.placeholder(t!("vtr2e_devotionCost"))
							.width(Size::flex(0.25))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("vtr2e_devotionDescription"))
					.width(Size::flex(1.0))
			)

			.child(
				RequiredDisciplinesElement::new(disciplines)
			)
			
			.child(
				Input::new(result)
					.multiline(true)
					.placeholder(t!("vtr2e_devotionResult"))
					.width(Size::flex(1.0))
			)
			
			.child(ContextMenuViewer::new())
	}
}

impl KeyExt for Vtr2eDevotionInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl Vtr2eDevotionInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
		};
	}
}
