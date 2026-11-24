use cofd::components::CofdSheetElement;
use cofd::data::sheet::CofdSheet;
use data::constants::{BackgroundColor, BorderColor, ButtonBackgroundColor,
	CornerRadius, TextColor};
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use freya::elements::extensions::BackgroundExt;
use freya::prelude::{App, ButtonLayoutThemePreference, ChildrenExt, ColorsSheet,
	ContainerExt, ContainerSizeExt, ContainerWithContentExt, Content, Direction,
	Gaps, Input, IntoElement, Preference, Size, Theme, dark_theme, rect,
	use_init_theme, use_state};
use freya::radio::{use_init_radio_station, use_radio};

use crate::components::HomeElement;

#[derive(Clone, PartialEq)]
pub struct OcsmApp;

impl App for OcsmApp
{
	fn render(&self) -> impl IntoElement
	{
		use_init_theme(appTheme);

		use_init_radio_station::<ActiveContent, DataChannel>(Default::default);
		
		use_init_radio_station::<CofdSheet, GameSystem>(Default::default);
		
		let currentContent = use_radio::<ActiveContent, DataChannel>(DataChannel::ActiveContent);
		
		let text = use_state(String::default);
		let element = match currentContent.read().clone()
		{
			ActiveContent::Home => HomeElement::new().into_element(),
			ActiveContent::Game(system) => match system
			{
				GameSystem::Cofd => CofdSheetElement::new().into_element(),
				_ => Input::new(text).into_element(),
			}
		};
		
		return rect()
			.background(BackgroundColor)
			.color(TextColor)
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.expanded()
			.padding(Gaps::new_all(15.0))
			.spacing(10.0)
			
			.child(element);
	}
}

/*
pub fn App() -> impl IntoElement
{
	use_init_theme(appTheme);
	
	use_init_radio_station::<AppStateData, DataChannel>(|| AppStateData::default());
	let appState = use_radio::<AppStateData, DataChannel>(DataChannel::AppState);
	
	let activeId = appState.read().activeId;
	let sheetData = appState.read().sheets.clone();
	
	let sheetListResult = match activeId
	{
		None => Some(sheetList()),
		Some(_) => None,
	};
	
	let sheetResult = match activeId
	{
		None => None,
		Some(id) => sheetData.generateElement(id),
	};
	
	let scrollView = ScrollView::new()
		.expanded()
		.maybe_child(sheetListResult)
		.maybe_child(sheetResult);
	
	return rect()
		.background(BackgroundColor)
		.color(TextColor)
		.direction(Direction::Vertical)
		.expanded()
		//.padding(Gaps::new_all(15.0))
		.spacing(10.0)
		.child(MenuElement())
		.child(scrollView);
}

fn sheetList() -> impl IntoElement
{
	return rect()
		.direction(Direction::Vertical)
		.spacing(15.0)
		.child(CofdSheetList())
		.child(Vtr2eSheetList());
}
*/

pub fn appTheme() -> Theme {
    let mut theme = dark_theme();
	
    theme.name = "ocsm";
	
	theme.colors = ColorsSheet
	{
		background: ButtonBackgroundColor,
		border: BorderColor,
		border_focus: BorderColor,
		//hover: ButtonHoverColor,
		text_primary: TextColor,
		..dark_theme().colors
	};
	
	theme.set(
		"button_layout",
		ButtonLayoutThemePreference
		{
			corner_radius: Preference::Specific(CornerRadius),
			height: Preference::Specific(Size::auto()),
			margin: Preference::Specific(Gaps::new_all(0.0)),
			padding: Preference::Specific(Gaps::new_symmetric(5.0, 10.0)),
			width: Preference::Specific(Size::auto()),
		}
	);
	
    return theme;
}
