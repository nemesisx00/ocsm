use cofd::components::CofdSheetElement;
use cofd::data::sheet::CofdSheet;
use data::constants::{BackgroundColor, BorderColor, ButtonBackgroundColor,
	CornerRadius, TextColor};
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use freya::elements::extensions::BackgroundExt;
use freya::i18n::{I18nConfig, Locale, langid, use_init_i18n};
use freya::prelude::{App, ButtonLayoutThemePreference, ChildrenExt, ColorsSheet,
	ContainerExt, ContainerSizeExt, ContainerWithContentExt, Content, Direction,
	Gaps, IntoElement, Preference, Size, Theme, dark_theme, rect, use_init_theme};
use freya::radio::{use_init_radio_station, use_radio};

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
		
		use_init_radio_station::<ActiveContent, DataChannel>(Default::default);
		use_init_radio_station::<CofdSheet, GameSystem>(Default::default);
		
		let currentContent = use_radio::<ActiveContent, DataChannel>(DataChannel::ActiveContent);
		
		let element = match currentContent.read().clone()
		{
			ActiveContent::Game(system) => match system
			{
				GameSystem::None => NewSheetElement::new().into_element(),
				GameSystem::Cofd => CofdSheetElement::new().into_element(),
			}
			
			ActiveContent::Home => HomeElement::new().into_element(),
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
