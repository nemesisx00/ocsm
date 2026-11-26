use components::burger::OcsmMenu;
use data::constants::BorderColor;
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use freya::components::Button;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, DecorationExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Border, BorderAlignment, Component, IntoElement,
	WritableUtils};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

#[derive(Clone, PartialEq)]
pub struct HomeElement;

impl Component for HomeElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut currentContent = use_radio::<ActiveContent, DataChannel>(DataChannel::ActiveContent);
		
		return rect()
			.cross_align(Alignment::Center)
			.expanded()
			.spacing(25.0)
			.vertical()
			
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
							.on_press(move |_| currentContent.set(ActiveContent::Game(GameSystem::None)))
							
							.child(t!("home_newSheet"))
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.enabled(false)
							
							.child(t!("home_loadSheet"))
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
			
			.child(t!("home_recentSheets"))
			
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
}
