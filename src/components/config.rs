use components::burger::OcsmMenu;
use components::input::NumericInput;
use data::config::{AppConfig, AppConfigFileName};
use data::enums::DataChannel;
use data::io::saveToAppConfig;
use data::state::AppState;
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt, ContainerSizeExt, ContainerWithContentExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, FontWeight, IntoElement, TextAlign,
	use_side_effect, use_state};
use freya::radio::{Radio, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use tracing::{error, info};

#[derive(Clone, PartialEq)]
pub struct ConfigElement;

impl Component for ConfigElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut appConfig = use_radio::<AppConfig, DataChannel>(DataChannel::AppConfig);
		let mut appState = use_radio::<AppState, DataChannel>(DataChannel::AppConfig);
		
		let maxRecentSheets = use_state(|| appConfig.read().maxRecentSheets as i64);
		
		use_side_effect(move || {
			appConfig.write().maxRecentSheets = maxRecentSheets() as usize;
			
			saveAppConfig(appConfig.clone());
		});
		
		use_side_effect(move || {
			appState.write().maxRecentSheets = appConfig.read().maxRecentSheets;
			// Don't truncate here, as this runs on every keystroke, so setting to 10 will likely first briefly set it to 1
		});
		
		return rect()
			.content(Content::Flex)
			.expanded()
			.spacing(25.0)
			.vertical()
			
			.child(
				label()
					.font_size(28.0)
					.font_weight(FontWeight::BOLD)
					.text(t!("config_title"))
					.text_align(TextAlign::Center)
					.width(Size::flex(1.0))
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.margin((0.0, 250.0, 0.0, 250.0))
					.spacing(10.0)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.font_weight(FontWeight::BOLD)
							.text(t!("config_maxRecentSheets"))
							.width(Size::flex(0.3))
					)
					
					.child(
						NumericInput::new(maxRecentSheets)
							.min(0)
							.width(Size::flex(1.0))
					)
			)
			
			.child(
				OcsmMenu::new()
					.home()
					.loadSheet()
					.newSheet()
			);
	}
}

impl ConfigElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}

fn saveAppConfig(
	appConfig: impl Into<Radio<AppConfig, DataChannel>>,
)
{
	match saveToAppConfig::<AppConfig>(AppConfigFileName, appConfig.into().read().cloned())
	{
		Err(e) => error!("Error saving appConfig: {:?}", e),
		Ok(_) => info!("Saved appConfig"),
	}
}
