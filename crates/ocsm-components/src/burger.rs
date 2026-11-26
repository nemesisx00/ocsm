use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use freya::components::{Menu, MenuButton};
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement, WritableUtils, use_state};
use freya::radio::use_radio;
use freya::torin::position::Position;
use freya::torin::size::Size;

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
		let mut currentContent = use_radio::<ActiveContent, DataChannel>(DataChannel::ActiveContent);
		
		let mut show = use_state(|| false);
		
		return rect()
			.position(Position::new_absolute())
			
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
							.on_press(move |_| currentContent.set(ActiveContent::Home))
							.child(t!("menu_home"))
					))
					
					.maybe_child(self.newSheet.then(||
						MenuButton::new()
							.on_press(move |_| currentContent.set(ActiveContent::Game(GameSystem::None)))
							.child(t!("menu_newSheet"))
					))
					
					.maybe_child(self.loadSheet.then(||
						MenuButton::new()
							.on_press(move |_| println!("This should trigger the load process"))
							.child(t!("menu_loadSheet"))
					))
					
					.maybe_child(self.saveSheet.then(||
						MenuButton::new()
							.on_press(move |_| println!("This should trigger the save process"))
							.child(t!("menu_saveSheet"))
					))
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
}
