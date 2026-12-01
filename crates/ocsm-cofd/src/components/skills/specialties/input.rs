use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::components::{Input, MenuItem, ScrollView, Select,
	SelectThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils, use_hook,
	use_side_effect, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use strum::IntoEnumIterator;

use crate::data::{CofdSkillNames, Specialty};

#[derive(Clone, PartialEq)]
pub struct CofdSpecialtyInput<T: CharacterSheet + PartialEq + 'static>
{
	index: usize,
	key: DiffKey,
	specialties: RadioSliceMut<T, Vec<Specialty>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdSpecialtyInput<T>
{
	fn render(&self) -> impl IntoElement
	{
		let specialty = self.specialties.read().get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let skillNames = use_hook(|| CofdSkillNames::iter()
			.map(|sn| sn.as_ref().to_string())
			.collect::<Vec<String>>());
		
		let mut skill = use_state(|| specialty.skill);
		let name = use_state(|| specialty.specialty.clone());
		
		let mut selected = use_state(|| match skillNames.iter().enumerate().find(|(_, sn)| sn == &skill().as_ref())
		{
			None => 0,
			Some((i, _)) => i,
		});
		
		use_side_effect({
			let index = self.index;
			let mut specialties = self.specialties.clone();
			move || {
				if let Some((_, spec)) = specialties.write().iter_mut()
					.enumerate()
					.find(|(i, _)| *i == index)
				{
					spec.skill = skill();
					spec.specialty = name.read().clone();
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
				Select::new()
					.selected_item(skillNames[selected()].clone())
					.width(Size::px(150.0))
					
					.child(
						ScrollView::new()
							.height(Size::px(175.0))
							.width(Size::px(150.0))
							
							.children(skillNames.iter().cloned().enumerate().map(|(i, sn)| {
								MenuItem::new()
									.selected(selected() == i)
									.on_press({
										let theSkillName = sn.clone();
										move |_| {
											selected.set(i);
											if let Some(skillName) = CofdSkillNames::iter().find(|v| v.as_ref() == &theSkillName)
											{
												skill.set(skillName);
											}
										}
									})
									
									.child(sn)
							}))
					)
			)
			
			.child(
				Input::new(name)
					.placeholder(t!("cofd_specialtiesName"))
					.width(Size::flex(1.0))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> KeyExt for CofdSpecialtyInput<T>
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdSpecialtyInput<T>
{
	pub fn new(
		index: impl Into<usize>,
		specialties: impl Into<RadioSliceMut<T, Vec<Specialty>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			index: index.into(),
			key: DiffKey::default(),
			specialties: specialties.into(),
		};
	}
}
