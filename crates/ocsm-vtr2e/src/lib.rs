pub mod components;
pub mod data;
pub mod io;
pub mod metadata;

use ::data::constants::{BackgroundColor, TextColor};
use freya::{components::{Preference, Theme}, prelude::Color};

use crate::components::{Vtr2eSheetElement, Vtr2eSheetElementThemePreference};

pub fn configureTheme(theme: &mut Theme)
{
	theme.set(
		Vtr2eSheetElement::ThemeKey,
		Vtr2eSheetElementThemePreference
		{
			accent: Preference::Specific(Color::from_rgb(153, 33, 44)),
			background: Preference::Specific(BackgroundColor),
			color: Preference::Specific(TextColor),
			dotColor: Preference::Specific(Color::from_rgb(144, 142, 142)),
			dotFill: Preference::Specific(Color::from_rgb(118, 7, 18)),
		}
	);
}
