use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::components::Input;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, use_side_effect,
	use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;

use crate::data::Weapon;

#[derive(Clone, PartialEq)]
pub struct CofdWeaponInput<T: CharacterSheet + PartialEq + 'static>
{
	index: usize,
	key: DiffKey,
	list: RadioSliceMut<T, Vec<Weapon>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdWeaponInput<T>
{
	fn render(&self) -> impl IntoElement
	{
		let weapon = self.list.read().get(self.index)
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
			let mut list = self.list.clone();
			move || {
				if let Some((_, wep)) = list.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					wep.clip = clip.read().clone();
					wep.damage = damage.read().clone();
					wep.name = name.read().clone();
					wep.initiative = initiative.read().clone();
					wep.range = range.read().clone();
					wep.size = size.read().clone();
					wep.strength = strength.read().clone();
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.horizontal()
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

impl<T: CharacterSheet + PartialEq + 'static> KeyExt for CofdWeaponInput<T>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdWeaponInput<T>
{
	pub fn new(
		index: impl Into<usize>,
		weapons: impl Into<RadioSliceMut<T, Vec<Weapon>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			list: weapons.into(),
		};
	}
}
