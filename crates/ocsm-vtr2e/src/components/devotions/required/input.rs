use std::collections::HashMap;

use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::{MenuItem, ScrollView, Select, SelectThemePartialExt,
	get_theme};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils,
	use_side_effect, use_state};
use freya::radio::{Writable, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use strum::IntoEnumIterator;

use crate::components::{Vtr2eSheetElementTheme, Vtr2eSheetElementThemePartial,
	Vtr2eSheetElementThemePreference};
use crate::data::{DisciplineNames, Vtr2eSheet};

#[derive(Clone, PartialEq)]
pub struct RequiredDisciplineInput
{
	name: String,
	key: DiffKey,
	map: Writable<HashMap<String, u64>>,
	theme: Option<Vtr2eSheetElementThemePartial>,
}

impl Component for RequiredDisciplineInput
{
	fn render(&self) -> impl IntoElement
	{
		let sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let mut name = use_state(|| self.name.clone());
		let value = use_state(|| StatefulValue::from(self.map.read().get(&self.name).cloned().unwrap_or_default()));
		
		let mut customNames = sheet.read().customDisciplines.iter()
			//.filter(|cd| cd.name == self.name || !self.map.read().keys().contains(&cd.name))
			.cloned()
			.map(|cd| cd.name)
			.collect::<Vec<_>>();
		
		let mut disciplineNames = DisciplineNames::iter()
			//.filter(|dn| dn.as_ref() == &self.name || !self.map.read().keys().contains(&dn.as_ref().to_string()))
			.map(|dn| dn.as_ref().to_string())
			.collect::<Vec<_>>();
		
		disciplineNames.append(&mut customNames);
		
		let mut selected = use_state(|| match disciplineNames.iter()
			.enumerate()
			.find(|(_, dn)| dn == &&name.read().cloned())
		{
			None => 0,
			Some((i, _)) => i,
		});
		
		let Vtr2eSheetElementTheme
		{
			accent: _accent,
            background: _background,
            color: _color,
            dotColor,
            dotFill,
        } = get_theme!(&self.theme, Vtr2eSheetElementThemePreference, "vtr2e_sheet_element");
		
		use_side_effect({
			let key = self.name.clone();
			let mut map = self.map.clone();
			move || {
				_ = map.write().remove(&key);
				map.write().insert(name.read().clone(), value().one);
			}
		});
		
		return rect()
			.content(Content::Flex)
			.cross_align(Alignment::Center)
			.horizontal()
			.width(Size::percent(33.0))
			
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
											name.set_if_modified(theDisciplineName.clone());
										}
									})
									
									.child(dn)
							})
					)
			))
			
			.child(
				StatefulTrack::new(value)
					.color(dotColor)
					.fill(dotFill)
					.mode(StatefulMode::CircleOne)
					.rowMainAlign(Alignment::Center)
					.width(Size::px(125.0))
			)
	}
}

impl KeyExt for RequiredDisciplineInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl RequiredDisciplineInput
{
	pub fn new(
		key: impl Into<String>,
		map: impl Into<Writable<HashMap<String, u64>>>,
	) -> Self
	{
		return Self
		{
			name: key.into(),
			key: Default::default(),
			map: map.into(),
			theme: None,
		};
	}
}
