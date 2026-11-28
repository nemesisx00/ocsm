use cofd::components::CofdSheetElement;
use cofd::data::sheet::CofdSheet;
use cofd::io::loadCofdSheet;
use data::constants::{BackgroundColor, BorderColor, ButtonBackgroundColor,
	CornerRadius, TextColor};
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use data::io::{SaveFile, loadAppDataFromFile, loadFileChooser, loadFromFile, saveAppDataToFile, saveFileChooser, saveToFile};
use data::state::{AppState, AppStateFileName};
use freya::elements::extensions::BackgroundExt;
use freya::i18n::{I18nConfig, Locale, langid, use_init_i18n};
use freya::prelude::{App, ButtonLayoutThemePreference, ChildrenExt, ColorsSheet,
	ContainerExt, ContainerSizeExt, ContainerWithContentExt, Content, Gaps,
	IntoElement, Preference, Size, Theme, WritableUtils, dark_theme, rect,
	use_init_theme, use_side_effect};
use freya::radio::{Radio, use_init_radio_station, use_radio};

use crate::components::HomeElement;
use crate::components::new::NewSheetElement;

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
		
		use_init_radio_station::<AppState, DataChannel>(|| match loadAppDataFromFile::<AppState>(AppStateFileName)
		{
			Err(e) => {
				println!("Error loading appState from file: {:?}", e);
				Default::default()
			},
			Ok(appState) => appState
		});
		
		use_init_radio_station::<CofdSheet, GameSystem>(Default::default);
		
		let appState = use_radio::<AppState, DataChannel>(DataChannel::AppState);
		let cofdSheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let activeContent = appState.read().activeContent;
		let element = match activeContent
		{
			ActiveContent::Game(system) => match system
			{
				GameSystem::None => NewSheetElement::new().into_element(),
				GameSystem::Cofd => CofdSheetElement::new().into_element(),
			}
			
			ActiveContent::Home => HomeElement::new().into_element(),
		};
		
		use_side_effect(move || {
			// Clear all sheet data and the current save path when appropriate
			if appState.read().activeContent == ActiveContent::Home
				|| appState.read().activeContent == ActiveContent::Game(GameSystem::None)
			{
				clearActiveSheetData(appState.clone(), cofdSheet.clone());
			}
			
			handleSaveRequest(appState.clone(), cofdSheet.clone());
			handleLoadRequest(appState.clone(), cofdSheet.clone());
		});
		
		return rect()
			.background(BackgroundColor)
			.color(TextColor)
			.content(Content::Flex)
			.expanded()
			.padding(Gaps::new_all(15.0))
			.spacing(10.0)
			.vertical()
			
			.child(element);
	}
}

fn clearActiveSheetData(
	appState: impl Into<Radio<AppState, DataChannel>>,
	cofdSheet: impl Into<Radio<CofdSheet, GameSystem>>,
)
{
	let mut appState = appState.into();
	let mut cofdSheet = cofdSheet.into();
	
	appState.write_silently().currentSavePath = None;
	cofdSheet.set_if_modified(Default::default());
}

/// Load sheet data from file if a load has been requested (`appState.read().loadRequested == true`).
fn handleLoadRequest(
	appState: impl Into<Radio<AppState, DataChannel>>,
	cofdSheet: impl Into<Radio<CofdSheet, GameSystem>>,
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
		
		if let Some(chosenPath) = chosenPath
		{
			match loadFromFile(chosenPath.clone())
			{
				Err(e) => println!("Failed to load sheet from file: {:?}", e),
				
				Ok((gameSystem, json)) => match gameSystem
				{
					GameSystem::Cofd => match loadCofdSheet(json, chosenPath.clone(), appState.clone(), cofdSheet.into())
					{
						Err(e) => println!("Failed parsing Cofd sheet: {:?}", e),
						Ok(_) => {
							println!("Successfully loaded sheet");
							appState.write().addRecentEntry(chosenPath, GameSystem::Cofd);
							saveAppState(appState.clone());
						},
					}
					
					_ => println!("Invalid game system value: {:?}", gameSystem),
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
	cofdSheet: impl Into<Radio<CofdSheet, GameSystem>>,
)
{
	let mut appState = appState.into();
	
	if appState.read().saveRequested
	{
		let savePath = match appState.read().currentSavePath.clone()
		{
			None => saveFileChooser(),
			Some(chosenPath) => Some(chosenPath),
		};
		
		if let Some(chosenPath) = savePath
		{
			let active = appState.read().activeContent;
			match active
			{
				ActiveContent::Game(system) => match system
				{
					GameSystem::Cofd => {
						println!("Saving Chronicles of Darkness sheet");
						let sheet = cofdSheet.into().read().clone();
						match saveToFile::<CofdSheet>(
							SaveFile::<CofdSheet>::new(GameSystem::Cofd, sheet),
							chosenPath.clone()
						)
						{
							Err(e) => println!("Failed to save sheet: {:?}", e),
							Ok(_) => {
								println!("Succeeded in saving sheet");
								appState.write().addRecentEntry(chosenPath.clone(), GameSystem::Cofd);
								saveAppState(appState.clone());
								appState.write().currentSavePath = Some(chosenPath);
							}
						}
					}
					
					_ => {}
				}
				_ => {}
			}
		}
		
		appState.write().saveRequested = false;
	}
}

fn saveAppState(
	appState: impl Into<Radio<AppState, DataChannel>>,
)
{
	match saveAppDataToFile::<AppState>(AppStateFileName, appState.into().read().cloned())
	{
		Err(e) => println!("Error saving appState: {:?}", e),
		Ok(_) => println!("Saved appState"),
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
	
    return theme;
}
