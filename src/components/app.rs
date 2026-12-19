use cofd::components::CofdSheetElement;
use cofd::data::CofdSheet;
use cofd::io::{loadCofdSheet, saveCofdSheet};
use data::config::{AppConfig, AppConfigFileName};
use data::constants::{BackgroundColor, BorderColor, ButtonBackgroundColor,
	CornerRadius, TextColor};
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use data::io::{loadFileChooser, loadFromAppConfig, loadFromAppData,
	loadFromFile, saveFileChooser, saveToAppData};
use data::state::{AppState, AppStateFileName};
use freya::elements::extensions::{BackgroundExt, EventHandlersExt};
use freya::i18n::{I18nConfig, Locale, langid, use_init_i18n};
use freya::prelude::{App, ButtonLayoutThemePreference, ChildrenExt, ColorsSheet,
	ContainerExt, ContainerSizeExt, ContainerWithContentExt, Content, Event,
	Gaps, IntoElement, Key, KeyboardEventData, NamedKey, Preference, Size,
	Theme, dark_theme, rect, use_hook, use_init_theme, use_side_effect};
use freya::radio::{Radio, use_init_radio_station, use_radio};
use tracing::{error, info, warn};
use vtr2e::components::Vtr2eSheetElement;
use vtr2e::data::Vtr2eSheet;
use vtr2e::io::{loadVtr2eSheet, saveVtr2eSheet};

use crate::state::SheetData;
use super::{AboutElement, ConfigElement, HomeElement, NewSheetElement};

#[derive(Clone, PartialEq)]
pub struct OcsmApp;

impl App for OcsmApp
{
	fn render(&self) -> impl IntoElement
	{
		use_init_i18n(|| {
			I18nConfig::new(langid!("en-US"))
				.with_locale(Locale::new_static(
					langid!("en-US"),
					include_str!("../../i18n/en-US.ftl")
				))
		});
		
		use_init_theme(appTheme);
		
		use_init_radio_station::<AppConfig, DataChannel>(|| match loadFromAppConfig::<AppConfig>(AppConfigFileName)
		{
			Err(e) => {
				error!("Error loading appConfig from file: {:?}", e);
				Default::default()
			}
			
			Ok(appConfig) => appConfig,
		});
		
		let appConfig = use_radio::<AppConfig, DataChannel>(DataChannel::AppConfig);
		
		use_init_radio_station::<AppState, DataChannel>(|| match loadFromAppData::<AppState>(AppStateFileName)
		{
			Err(e) => {
				error!("Error loading appState from file: {:?}", e);
				appConfig.read().cloned().into()
			}
			
			Ok(appState) => {
				let mut appState = appState;
				appState.maxRecentSheets = appConfig.read().maxRecentSheets;
				appState.truncateRecentSheets();
				appState
			}
		});
		
		use_init_radio_station::<CofdSheet, GameSystem>(Default::default);
		use_init_radio_station::<Vtr2eSheet, GameSystem>(Default::default);
		
		let mut appState = use_radio::<AppState, DataChannel>(DataChannel::AppState);
		
		let sheetData = SheetData
		{
			cofd: use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd),
			vtr2e: use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e),
		};
		
		use_hook(|| saveAppState(appState.clone()));
		
		let activeContent = appState.read().activeContent;
		let element = match activeContent
		{
			ActiveContent::Game(system) => match system
			{
				GameSystem::None => NewSheetElement::new().into_element(),
				GameSystem::Cofd => CofdSheetElement::new().into_element(),
				GameSystem::Vtr2e => Vtr2eSheetElement::new().into_element(),
			}
			
			ActiveContent::Config => ConfigElement::new().into_element(),
			ActiveContent::Home => HomeElement::new().into_element(),
		};
		
		use_side_effect(move || {
			// Clear all sheet data and the current save path when appropriate
			if appState.read().activeContent == ActiveContent::Home
				|| appState.read().activeContent == ActiveContent::Game(GameSystem::None)
			{
				clearActiveSheetData(appState.clone(), sheetData.clone());
			}
			
			handleSaveRequest(appState.clone(), sheetData.clone());
			handleLoadRequest(appState.clone(), sheetData.clone());
		});
		
		return rect()
			.background(BackgroundColor)
			.color(TextColor)
			.content(Content::Flex)
			.expanded()
			.padding(15.0)
			.spacing(10.0)
			.vertical()
			
			.on_global_key_up(move |e: Event<KeyboardEventData>| {
				if e.key == Key::Named(NamedKey::F1) && !appState.read().showAbout
				{
					appState.write().showAbout = true;
				}
				else if e.key == Key::Named(NamedKey::Escape) && appState.read().showAbout
				{
					appState.write().showAbout = false;
				}
			})
			
			.child(element)
			
			.maybe_child(appState.read().showAbout.then(||
				AboutElement::new()
			))
	}
}

fn clearActiveSheetData(
	appState: impl Into<Radio<AppState, DataChannel>>,
	sheetData: impl Into<SheetData>,
)
{
	let mut appState = appState.into();
	let mut sheetData = sheetData.into();
	
	appState.write_silently().currentSavePath = None;
	sheetData.clearAll();
}

/// Load sheet data from file if a load has been requested (`appState.read().loadRequested == true`).
fn handleLoadRequest(
	appState: impl Into<Radio<AppState, DataChannel>>,
	sheetData: impl Into<SheetData>,
)
{
	let mut appState = appState.into();
	
	if appState.read().loadRequested
	{
		let chosenPath = match appState.read().loadPath.clone()
		{
			None => loadFileChooser(),
			Some(path) => Some(path),
		};
		
		match chosenPath
		{
			None => error!("No chosen path when attempting to load a sheet."),
			
			Some(chosenPath) => {
				let sheetData = sheetData.into();
				match loadFromFile(chosenPath.clone())
				{
					Err(e) => error!("Failed to load sheet from file: {:?}", e),
					
					Ok((gameSystem, json)) => match gameSystem
					{
						GameSystem::Cofd => match loadCofdSheet(json, chosenPath.clone(), appState, sheetData.cofd)
						{
							Err(e) => error!("Failed parsing Cofd sheet: {:?}", e),
							Ok(_) => info!("Successfully loaded sheet"),
						}
						
						GameSystem::Vtr2e => match loadVtr2eSheet(json, chosenPath.clone(), appState, sheetData.vtr2e)
						{
							Err(e) => error!("Failed parsing Vtr2e sheet: {:?}", e),
							Ok(_) => info!("Successfully loaded sheet"),
						}
						
						_ => warn!("Invalid game system value: {:?}", gameSystem),
					}
				}
			}
		}
		
		appState.write().loadPath = None;
		appState.write().loadRequested = false;
	}
}

/// Save the current sheet data to file if a save has been requested (`appState.read().saveRequested == true`).
fn handleSaveRequest(
	appState: impl Into<Radio<AppState, DataChannel>>,
	sheetData: impl Into<SheetData>,
)
{
	let mut appState = appState.into();
	
	if appState.read().saveRequested
	{
		let chosenPath = match appState.read().currentSavePath.clone()
		{
			None => saveFileChooser(),
			Some(path) => Some(path),
		};
		
		match chosenPath
		{
			None => error!("No chosen path when attempting to save a sheet."),
			
			Some(chosenPath) => {
				let sheetData = sheetData.into();
				let active = appState.read().activeContent;
				match active
				{
					ActiveContent::Game(system) => match system
					{
						GameSystem::Cofd => saveCofdSheet(appState, sheetData.cofd, chosenPath),
						GameSystem::Vtr2e => saveVtr2eSheet(appState, sheetData.vtr2e, chosenPath),
						_ => {}
					}
					
					_ => {}
				}
			}
		}
		
		appState.write().saveRequested = false;
	}
}

fn saveAppState(
	appState: impl Into<Radio<AppState, DataChannel>>,
)
{
	match saveToAppData::<AppState>(AppStateFileName, appState.into().read().cloned())
	{
		Err(e) => error!("Error saving appState: {:?}", e),
		Ok(_) => info!("Saved appState"),
	}
}

pub fn appTheme() -> Theme {
    let mut theme = dark_theme();
	
    theme.name = "ocsm";
	
	theme.colors = ColorsSheet
	{
		background: ButtonBackgroundColor,
		border: BorderColor,
		border_focus: BorderColor,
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

	cofd::configureTheme(&mut theme);
	vtr2e::configureTheme(&mut theme);
	
    return theme;
}
