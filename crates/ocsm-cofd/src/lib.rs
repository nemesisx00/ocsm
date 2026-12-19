pub mod components;
pub mod data;
pub mod io;
pub mod metadata;

use ::data::constants::{BackgroundColor, TextColor};
use freya::components::{Preference, Theme};
use freya::prelude::Color;

use crate::components::{CofdSheetElement, CofdSheetElementThemePreference};

pub fn configureTheme(theme: &mut Theme)
{
	theme.set(
		CofdSheetElement::ThemeKey,
		CofdSheetElementThemePreference
		{
			accent: Preference::Specific(Color::from_rgb(110, 119, 135)),
			background: Preference::Specific(BackgroundColor),
			color: Preference::Specific(TextColor),
			dotColor: Preference::Specific(TextColor),
			dotFill: Preference::Specific(Color::from_rgb(80, 90, 107)),
		}
	);
}
