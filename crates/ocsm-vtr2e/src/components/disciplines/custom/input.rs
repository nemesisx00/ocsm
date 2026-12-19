use components::metadata::MetadataContextMenu;
use components::stateful::StatefulTrack;
use data::constants::{BackgroundColor, ButtonBackgroundColor};
use data::enums::DataChannel;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::{ContextMenu, Input, get_theme};
use freya::elements::extensions::{BackgroundExt, ChildrenExt, ContainerExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, EventHandlersExt,
	KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils,
	use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::components::{Vtr2eSheetElementTheme, Vtr2eSheetElementThemePartial,
	Vtr2eSheetElementThemePreference};
use crate::data::Vtr2eSheet;
use crate::metadata::Vtr2eMetadata;

#[derive(Clone, PartialEq)]
pub struct CustomDisciplineInput
{
	index: usize,
	key: DiffKey,
	theme: Option<Vtr2eSheetElementThemePartial>,
}

impl Component for CustomDisciplineInput
{
	fn render(&self) -> impl IntoElement
	{
		let metadata = use_radio::<Vtr2eMetadata, DataChannel>(DataChannel::Metadata);
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let discipline = sheet.read().customDisciplines.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let description = use_state(|| discipline.description.clone());
		let name = use_state(|| discipline.name.clone());
		let value = use_state(|| StatefulValue::from(discipline.value));
		
		let mut contextMenu = use_state(|| false);
		let mut hover = use_state(|| false);
		let mut updateMetadata = use_state(|| false);
		
		let Vtr2eSheetElementTheme
		{
			accent: _accent,
            background: _background,
            color: _color,
            dotColor,
            dotFill,
        } = get_theme!(&self.theme, Vtr2eSheetElementThemePreference, "vtr2e_sheet_element");
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some(discipline) = sheet.write().customDisciplines.get_mut(index)
				{
					discipline.description = description.read().clone();
					discipline.name = name.read().clone();
					discipline.value = value().one;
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
					if let Some(item) = sheet.read().customDisciplines
						.get(index)
					{
						isAlreadyMetadata = metadata.read().disciplines.contains(&item);
					}
					
					if isAlreadyMetadata
					{
						let found = metadata.read().disciplines.iter()
							.cloned()
							.enumerate()
							.find(|(_, d)| d == &discipline);
						
						if let Some((i, _)) = found
						{
							metadata.write().disciplines.remove(i);
						}
					}
					else
					{
						if let Some(item) = sheet.read().customDisciplines.get(index)
						{
							metadata.write().disciplines.push(item.clone());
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
			.spacing(5.0)
			.padding(5.0)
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
							.placeholder(t!("vtr2e_customDisciplineName"))
							.width(Size::flex(1.0))
					)
					
					.child(
						StatefulTrack::new(value)
							.color(dotColor)
							.fill(dotFill)
							.mode(StatefulMode::CircleOne)
							.rowMainAlign(Alignment::Center)
							.width(Size::px(125.0))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("vtr2e_customDisciplineDescription"))
					.width(Size::flex(1.0))
			)
	}
}

impl KeyExt for CustomDisciplineInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CustomDisciplineInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
			theme: None,
		};
	}
}
