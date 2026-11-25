use data::game::GameSystem;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;

use crate::data::items::Weapon;
use crate::data::sheet::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdWeaponInput
{
	index: usize,
	key: DiffKey,
}

impl Component for CofdWeaponInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let weapon = sheet.read().weapons.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let clip = use_state(|| weapon.clip.clone());
		let damage = use_state(|| weapon.damage.clone());
		let initiative = use_state(|| weapon.initiative.clone());
		let name = use_state(|| weapon.name.clone());
		let range = use_state(|| weapon.range.clone());
		let size = use_state(|| weapon.size.clone());
		let strength = use_state(|| weapon.strength.clone());
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some((_, wep)) = sheet.write().weapons.iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					wep.update(&Weapon
					{
						clip: clip.read().clone(),
						damage: damage.read().clone(),
						name: name.read().clone(),
						initiative: initiative.read().clone(),
						range: range.read().clone(),
						size: size.read().clone(),
						strength: strength.read().clone(),
					});
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.direction(Direction::Horizontal)
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				Input::new(name)
					.placeholder(t!("cofd_weaponsName"))
					.width(Size::flex(1.0))
			)
			
			.child(
				Input::new(damage)
					.placeholder(t!("cofd_weaponsDamage"))
					.width(Size::flex(0.19))
			)
			
			.child(
				Input::new(range)
					.placeholder(t!("cofd_weaponsRange"))
					.width(Size::flex(0.18))
			)
			
			.child(
				Input::new(clip)
					.placeholder(t!("cofd_weaponsClip"))
					.width(Size::flex(0.12))
			)
			
			.child(
				Input::new(initiative)
					.placeholder(t!("cofd_weaponsInitiative"))
					.width(Size::flex(0.18))
			)
			
			.child(
				Input::new(strength)
					.placeholder(t!("cofd_weaponsStrength"))
					.width(Size::flex(0.18))
			)
			
			.child(
				Input::new(size)
					.placeholder(t!("cofd_weaponsSize"))
					.width(Size::flex(0.12))
			);
	}
}

impl KeyExt for CofdWeaponInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl CofdWeaponInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
		};
	}
}
