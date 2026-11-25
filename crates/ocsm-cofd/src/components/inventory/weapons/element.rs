use components::buttons::IconButton;
use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::use_radio;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::items::Weapon;
use crate::data::sheet::CofdSheet;

use super::input::CofdWeaponInput;

#[derive(Clone, PartialEq)]
pub struct CofdWeaponsElement;

impl Component for CofdWeaponsElement
{
	fn render(&self) -> impl IntoElement
	{
		let sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		return rect()
			.direction(Direction::Vertical)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.direction(Direction::Horizontal)
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(t!("cofd_weaponsLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| sheet.write().weapons.push(Weapon::default())
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| _ = sheet.write().weapons.pop()
							})
					)
			)
			
			.children(
				sheet.read().weapons
					.iter()
					.enumerate()
					.map(|(i, _)| CofdWeaponInput::new(i)
						.key(i))
			);
	}
}

impl CofdWeaponsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
