use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use data::state::AppState;
use freya::components::{ImageSource, Menu, MenuButton, SvgViewer};
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, EffectExt, LayerExt};
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Color, Component, IntoElement, Layer, Platform,
	WinitPlatformExt, WritableUtils, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::position::Position;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

use crate::buttons::IconButton;

#[derive(Clone, Default, PartialEq)]
pub struct OcsmMenu
{
	home: bool,
	loadSheet: bool,
	newSheet: bool,
	saveSheet: bool,
}

impl Component for OcsmMenu
{
	fn render(&self) -> impl IntoElement
	{
		let mut appState = use_radio::<AppState, DataChannel>(DataChannel::AppState);
		
		let mut show = use_state(|| false);
		
		return rect()
			.cursor(CursorIcon::Pointer)
			.layer(Layer::Overlay)
			.position(
				Position::new_global()
					.top(15.0)
					.left(15.0)
			)
			.vertical()
			
			.child(
				IconButton::new(lucide::menu())
					.height(Size::px(32.0))
					.innerHeight(Size::px(24.0))
					.innerWidth(Size::px(24.0))
					.width(Size::px(32.0))
					.onPress(move |_| show.toggle())
			)
			
			.maybe_child(show().then(|| {
				Menu::new()
					.on_close(move |_| show.set(false))
					
					.maybe_child(self.home.then(||
						MenuButton::new()
							.on_press(move |_| appState.write().activate(ActiveContent::Home))
							
							.child(self.generateIconButton(
								t!("menu_home"),
								lucide::house()
							))
					))
					
					.maybe_child(self.newSheet.then(||
						MenuButton::new()
							.on_press(move |_| appState.write().activate(GameSystem::None))
							
							.child(self.generateIconButton(
								t!("menu_newSheet"),
								lucide::file()
							))
					))
					
					.maybe_child(self.loadSheet.then(||
						MenuButton::new()
							.on_press(move |_| appState.write().loadRequested = true)
							
							.child(self.generateIconButton(
								t!("menu_loadSheet"),
								lucide::folder_open()
							))
					))
					
					.maybe_child(self.saveSheet.then(||
						MenuButton::new()
							.on_press(move |_| appState.write().saveRequested = true)
							
							.child(self.generateIconButton(
								t!("menu_saveSheet"),
									lucide::save()
							))
					))
					
					.child(
						MenuButton::new()
							.on_press(move |_| appState.write().showAbout = true)
							.child(self.generateButton(t!("menu_about")))
					)
					
					.child(
						MenuButton::new()
							.on_press({
								let this = self.clone();
								move |_| this.quitHandler()
							})
							
							.child(self.generateColoredButton(
								t!("menu_quit"),
								lucide::app_window(),
								Color::from_rgb(200, 75, 75)
							))
					)
			}));
	}
}

impl OcsmMenu
{
	pub fn new() -> Self
	{
		return Self::default();
	}
	
	/// Display all menu items
	pub fn toggleAll(mut self) -> Self
	{
		self.home = true;
		self.loadSheet = true;
		self.newSheet = true;
		self.saveSheet = true;
		
		return self;
	}
	
	/// Display the `Home` menu item
	pub fn home(mut self) -> Self
	{
		self.home = true;
		return self;
	}
	
	/// Display the `Load Sheet` menu item
	pub fn loadSheet(mut self) -> Self
	{
		self.loadSheet = true;
		return self;
	}
	
	/// Display the `New Sheet` menu item
	pub fn newSheet(mut self) -> Self
	{
		self.newSheet = true;
		return self;
	}
	
	/// Display the `Save Sheet` menu item
	pub fn saveSheet(mut self) -> Self
	{
		self.saveSheet = true;
		return self;
	}
	
	#[allow(unused)]
	fn generateButton(&self,
		text: impl IntoElement,
	) -> Rect
	{
		return rect()
			.cross_align(Alignment::Center)
			.horizontal()
			.spacing(5.0)
			
			.child(text);
	}
	
	fn generateIconButton(&self,
		text: impl IntoElement,
		icon: impl Into<ImageSource>,
	) -> Rect
	{
		return self.generateColoredButton(text, icon, None);
	}
	
	fn generateColoredButton(&self,
		text: impl IntoElement,
		icon: impl Into<ImageSource>,
		color: impl Into<Option<Color>>,
	) -> Rect
	{
		let iconSize = Size::px(16.0);
		
		let mut svg = SvgViewer::new(icon)
			.height(iconSize.clone())
			.width(iconSize);
		
		if let Some(color) = color.into()
		{
			svg = svg.color(color);
		}
		
		return rect()
			.cross_align(Alignment::Center)
			.horizontal()
			.spacing(5.0)
			
			.child(svg)
			.child(text);
	}
	
	fn quitHandler(&self)
	{
		let platform = Platform::get();
		platform.close_window(platform.current_window().id.into());
	}
}
