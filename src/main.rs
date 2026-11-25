mod components;
//mod constants;
//mod data;
//mod gamesystems;
//mod io;
//mod menu;

use data::constants::{AppTitle, BackgroundColor, DefaultWindowSize,
	MinimumWindowSize};
use freya::prelude::{LaunchConfig, WindowConfig, launch};
use crate::components::OcsmApp;

fn main()
{
	launch(LaunchConfig::new()
		.with_window(
			WindowConfig::new_app(OcsmApp)
				.with_background(BackgroundColor)
				.with_min_size(MinimumWindowSize.0, MinimumWindowSize.1)
				.with_size(DefaultWindowSize.0, DefaultWindowSize.1)
				.with_title(AppTitle)
				.with_transparency(false)
		)
	);
}
