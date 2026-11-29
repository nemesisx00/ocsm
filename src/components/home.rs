use std::collections::HashMap;

use components::burger::OcsmMenu;
use data::constants::{BorderColor, DateTimeFormat_12, DateTimeFormat_24};
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use data::io::saveAppState;
use data::state::{AppState, RecentSheetEntry};
use freya::components::Button;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, DecorationExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::prelude::{Border, BorderAlignment, Component, FontWeight, IntoElement, IntoWritableSetter, TextAlign, WritableSetter, use_hook, use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;
use itertools::Itertools;
use jiff::tz::TimeZone;

#[derive(Clone, PartialEq)]
pub struct HomeElement;

impl Component for HomeElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut appState = use_radio::<AppState, DataChannel>(DataChannel::AppState);
		
		let entryClicked = use_state(|| None);
		
		let entriesElement = self.renderRecentEntries(
			appState.read().recentSheets.clone(),
			entryClicked.into_writable_setter()
		);
		
		use_hook(|| {
			appState.write().truncateRecentSheets();
			saveAppState(appState.clone());
		});
		
		use_side_effect(move || {
			if let Some(entry) = entryClicked.read().clone()
			{
				appState.write().loadPath = Some(entry.filePath.clone());
				appState.write().loadRequested = true;
			}
		});
		
		return rect()
			.expanded()
			.spacing(25.0)
			.vertical()

			.child(
				label()
					.font_size(28.0)
					.font_weight(FontWeight::BOLD)
					.text(t!("appTitle"))
					.text_align(TextAlign::Center)
					.width(Size::Fill)
			)
			
			.child(
				rect()
					.center()
					.content(Content::Flex)
					.horizontal()
					.spacing(25.0)
					.width(Size::Fill)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| {
								appState.write().activate(GameSystem::None);
								appState.write().currentSavePath = None;
							})
							
							.child(t!("home_newSheet"))
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| appState.write().loadRequested = true)
							
							.child(t!("home_loadSheet"))
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| appState.write().activate(ActiveContent::Config))
							
							.child(t!("home_config"))
					)
			)
			
			.child(
				rect()
					.border(
						Border::new()
							.alignment(BorderAlignment::Center)
							.fill(BorderColor)
							.width(0.5)
					)
					.width(Size::percent(80.0))
			)
			
			.child(
				label()
					.font_size(28.0)
					.font_weight(FontWeight::BOLD)
					.text(t!("home_recentSheets"))
					.text_align(TextAlign::Center)
					.width(Size::Fill)
			)
			
			.child(entriesElement)
			
			.child(
				OcsmMenu::new()
					.newSheet()
					.loadSheet()
			);
	}
}

impl HomeElement
{
	pub fn new() -> impl IntoElement
	{
		return Self {};
	}

	fn renderRecentEntries(&self,
		recentEntries: Vec<RecentSheetEntry>,
		clickedEntry: impl Into<WritableSetter<Option<RecentSheetEntry>>>,
	) -> Rect
	{
		let clickedEntry = clickedEntry.into();
		
		let mut entries = HashMap::<GameSystem, Vec<RecentSheetEntry>>::new();
		for entry in recentEntries.clone().into_iter()
		{
			if !entries.contains_key(&entry.gameSystem)
			{
				entries.insert(entry.gameSystem, vec![]);
			}
			
			if let Some(list) = entries.get_mut(&entry.gameSystem)
			{
				list.push(entry);
			}
		}
		
		let entries = entries.iter()
			.sorted_by_key(|e| e.0)
			.map(|(game, list)| self.generateRecentEntryListElement(game, list, clickedEntry.clone()));
		
		return rect()
			.content(Content::wrap_spacing(10.0))
			.horizontal()
			.main_align(Alignment::Center)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.children(entries);
	}
	
	fn generateRecentEntryListElement(&self,
		game: &GameSystem,
		list: &Vec<RecentSheetEntry>,
		clickedEntry: impl Into<WritableSetter<Option<RecentSheetEntry>>>,
	) -> Rect
	{
		let clickedEntry = clickedEntry.into();
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.spacing(5.0)
			.vertical()
			.width(Size::percent(33.0))
			
			.child(
				label()
					.font_size(20.0)
					.font_weight(FontWeight::BOLD)
					.text(game.translated())
					.text_align(TextAlign::Center)
					.width(Size::Fill)
			)
			
			.children(list.iter()
				.filter(|entry| entry.validate())
				.map(|entry| self.generateRecentEntryElement(entry, clickedEntry.clone()))
			);
	}
	
	fn generateRecentEntryElement(&self,
		entry: &RecentSheetEntry,
		clickedEntry: impl Into<WritableSetter<Option<RecentSheetEntry>>>,
	) -> Button
	{
		let mut clickedEntry = clickedEntry.into();

		let fileName = entry.filePath.file_name()
			.unwrap()
			.to_str()
			.unwrap()
			.to_string();
		
		let dateTime = entry.timestamp.with_time_zone(TimeZone::system());
		let _timestamp24 = dateTime.strftime(DateTimeFormat_24).to_string();
		let timestamp = dateTime.strftime(DateTimeFormat_12).to_string();
		
		return Button::new()
			.cursor(CursorIcon::Pointer)
			.on_press({
				let entry = entry.clone();
				move |_| clickedEntry.set(Some(entry.clone()))
			})
			
			.child(
				rect()
					.content(Content::Flex)
					.center()
					.horizontal()
					.spacing(10.0)
					.width(Size::percent(80.0))
					
					.child(
						label()
							.text(fileName)
							.width(Size::flex(0.6))
					)
					
					.child(
						label()
							.font_size(10.0)
							.text(timestamp)
							.text_align(TextAlign::End)
							.width(Size::flex(0.4))
					)
			);
	}
}
