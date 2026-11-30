use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::{Input, MenuItem, ScrollView, Select,
	SelectThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils, use_hook,
	use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use strum::IntoEnumIterator;

use crate::data::{Vtr2eDisciplineNames, Vtr2eSheet};

#[derive(Clone, PartialEq)]
pub struct Vtr2eDisciplineInput
{
	index: usize,
	key: DiffKey,
}

impl Component for Vtr2eDisciplineInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let discipline = sheet.read().disciplines.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let description = use_state(|| discipline.description.clone());
		let mut name = use_state(|| discipline.name);
		let value = use_state(|| StatefulValue::from(discipline.value));
		
		let usedDisciplineNames = sheet.read().disciplines.iter()
			.map(|d| d.name)
			.filter(|dn| dn != &name())
			.collect::<Vec<_>>();
		
		let disciplineNames = use_hook(|| Vtr2eDisciplineNames::iter()
			.filter(|dn| dn == &Vtr2eDisciplineNames::Custom || !usedDisciplineNames.contains(dn))
			.map(|dn| dn.as_ref().to_string())
			.collect::<Vec<String>>());
		
		let mut selected = use_state(|| match disciplineNames.iter().enumerate()
			.find(|(_, dn)| dn == &name().as_ref())
		{
			None => 0,
			Some((i, _)) => i,
		});
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some(discipline) = sheet.write().disciplines.get_mut(index)
				{
					discipline.description = description.read().clone();
					discipline.name = name();
					discipline.value = value().one;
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
					.selected_item(disciplineNames.get(selected()).cloned().unwrap_or_default())
					.width(Size::px(150.0))
					
					.child(
						ScrollView::new()
							.height(Size::px(175.0))
							.width(Size::px(150.0))
							
							.children(disciplineNames.iter().cloned().enumerate().map(|(i, dn)| {
								MenuItem::new()
									.selected(selected() == i)
									.on_press({
										let theDisciplineName = dn.clone();
										move |_| {
											selected.set(i);
											if let Some(disciplineName) = Vtr2eDisciplineNames::iter()
												.find(|v| v.as_ref() == &theDisciplineName)
											{
												name.set(disciplineName);
											}
										}
									})
									
									.child(dn)
							})
					)
			))
			
			.child(
				StatefulTrack::new(value)
					.mode(StatefulMode::CircleOne)
					.rowMainAlign(Alignment::Center)
					.width(Size::flex(0.2))
			)
			
			.child(
				Input::new(description)
					.width(Size::flex(1.0))
			)
	}
}

impl KeyExt for Vtr2eDisciplineInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl Vtr2eDisciplineInput
{
	pub fn new(index: impl Into<usize>) -> Self
	{
		return Self
		{
			index: index.into(),
			key: Default::default(),
		};
	}
}
