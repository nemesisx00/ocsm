use components::input::NumericInput;
use components::metadata::MetadataContextMenu;
use components::stateful::StatefulTrack;
use data::constants::{BackgroundColor, ButtonBackgroundColor};
use data::enums::DataChannel;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::{ContextMenu, ContextMenuViewer, Input, get_theme};
use freya::elements::extensions::{BackgroundExt, ChildrenExt, ContainerExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, EventHandlersExt,
	KeyExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, TextAlign, WritableUtils,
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
pub struct ThebanMiracleInput
{
	index: usize,
	key: DiffKey,
	theme: Option<Vtr2eSheetElementThemePartial>,
}

impl Component for ThebanMiracleInput
{
	fn render(&self) -> impl IntoElement
	{
		let metadata = use_radio::<Vtr2eMetadata, DataChannel>(DataChannel::Metadata);
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let miracle = sheet.read().miracles.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let contested = use_state(|| miracle.contested.clone().unwrap_or_default());
		let description = use_state(|| miracle.description.clone());
		let level = use_state(|| StatefulValue::from(miracle.level));
		let name = use_state(|| miracle.name.clone());
		let sacrament = use_state(|| miracle.sacrament.clone());
		let targetSuccesses = use_state(|| miracle.targetSuccesses as i64);
		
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
			move || if let Some(miracle) = sheet.write().miracles.get_mut(index)
			{
				miracle.contested = match contested.read().is_empty()
				{
					false => Some(contested.read().clone()),
					true => None,
				};
				miracle.description = description.read().clone();
				miracle.level = level().one;
				miracle.name = name.read().clone();
				miracle.sacrament = sacrament.read().clone();
				miracle.targetSuccesses = targetSuccesses() as u64;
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
					if let Some(item) = sheet.read().miracles
						.get(index)
					{
						isAlreadyMetadata = metadata.read().miracles.contains(&item);
					}
					
					if isAlreadyMetadata
					{
						let found = metadata.read().miracles.iter()
							.cloned()
							.enumerate()
							.find(|(_, item)| item == &miracle);
						
						if let Some((i, _)) = found
						{
							metadata.write().miracles.remove(i);
						}
					}
					else
					{
						if let Some(item) = sheet.read().miracles.get(index)
						{
							metadata.write().miracles.push(item.clone());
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
				if let Some(item) = sheet.read().miracles
					.get(index)
				{
					isAlreadyMetadata = metadata.read().miracles.contains(&item);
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
			.cross_align(Alignment::SpaceBetween)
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
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(name)
							.placeholder(t!("vtr2e_ritualName"))
							.width(Size::flex(1.0))
					)
					/*
					.child(
						label()
							.text(t!("vtr2e_ritualLevel"))
							.text_align(TextAlign::End)
							.width(Size::flex(0.075))
					)
					*/
					.child(
						StatefulTrack::new(level)
							.color(dotColor)
							.fill(dotFill)
							.minimumValue(1u64)
							.mode(StatefulMode::CircleOne)
							.rowMainAlign(Alignment::Center)
							.width(Size::px(125.0))
					)
			)
			
			.child(
				Input::new(sacrament)
					.placeholder(t!("vtr2e_ritualSacrament"))
					.width(Size::flex(1.0))
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(contested)
							.placeholder(t!("vtr2e_ritualContested"))
							.width(Size::flex(1.0))
					)
					
					.child(
						label()
							.text(t!("vtr2e_ritualTargetSuccesses"))
							.text_align(TextAlign::End)
							.width(Size::flex(0.22))
					)
					
					.child(
						NumericInput::new(targetSuccesses)
							.min(1)
							.width(Size::flex(0.2))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.width(Size::flex(1.0))
			)
			
			.child(ContextMenuViewer::new())
	}
}

impl KeyExt for ThebanMiracleInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl ThebanMiracleInput
{
	pub fn new(
		index: impl Into<usize>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
			theme: None,
		};
	}
}
