use components::buttons::IconButton;
use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement, TextAlign};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Weapon;
use super::input::CofdWeaponInput;

#[derive(Clone, PartialEq)]
pub struct CofdWeaponsElement<T: CharacterSheet + PartialEq + 'static>
{
	list: RadioSliceMut<T, Vec<Weapon>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdWeaponsElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let list = self.list.read()
			.clone()
			.into_iter()
			.enumerate();
		
		return rect()
			.spacing(5.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.horizontal()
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
								let mut list = self.list.clone();
								move |_| list.write().push(Default::default())
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut list = self.list.clone();
								move |_| _ = list.write().pop()
							})
					)
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						label()
							.text(t!("cofd_weaponsName"))
							.text_align(TextAlign::Center)
							.width(Size::flex(1.0))
					)
					
					.child(
						label()
							.text(t!("cofd_weaponsDamage"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.19))
					)
					
					.child(
						label()
							.text(t!("cofd_weaponsRange"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.18))
					)
					
					.child(
						label()
							.text(t!("cofd_weaponsClip"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.12))
					)
					
					.child(
						label()
							.text(t!("cofd_weaponsInitiative"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.18))
					)
					
					.child(
						label()
							.text(t!("cofd_weaponsStrength"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.18))
					)
					
					.child(
						label()
							.text(t!("cofd_weaponsSize"))
							.text_align(TextAlign::Center)
							.width(Size::flex(0.12))
					)
			)
			
			.children(list
				.map(|(i, _)| CofdWeaponInput::new(i, self.list.clone()).key(i))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdWeaponsElement<T>
{
	pub fn new(
		weapon: impl Into<RadioSliceMut<T, Vec<Weapon>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			list: weapon.into(),
		};
	}
}
