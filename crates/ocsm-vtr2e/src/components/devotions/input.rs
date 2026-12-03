use cofd::data::CofdAction;
use data::game::GameSystem;
use freya::components::{Input, MenuItem, ScrollView, Select,
	SelectThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, DiffKey, IntoElement, WritableUtils, use_hook,
	use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::content::Content;
use freya::torin::size::Size;
use strum::IntoEnumIterator;

use crate::data::Vtr2eSheet;
use super::required::RequiredDisciplinesElement;

#[derive(Clone, PartialEq)]
pub struct Vtr2eDevotionInput
{
	index: usize,
	key: DiffKey,
}

impl Component for Vtr2eDevotionInput
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let devotion = sheet.read().devotions.get(self.index)
			.cloned()
			.unwrap_or_default();
		
		let mut action = use_state(|| devotion.action);
		let cost = use_state(|| devotion.cost.clone());
		let description = use_state(|| devotion.description.clone());
		let dicePool = use_state(|| devotion.dicePool.clone());
		let disciplines = use_state(|| devotion.disciplines.clone());
		let name = use_state(|| devotion.name);
		let result = use_state(|| devotion.result.clone());
		
		let actionNames = use_hook(|| CofdAction::iter()
			.map(|an| an.as_ref().to_string())
			.collect::<Vec<String>>());
		
		let mut selected = use_state(|| match actionNames.iter()
			.enumerate()
			.find(|(_, dn)| dn == &action().as_ref())
		{
			None => 0,
			Some((i, _)) => i,
		});
		
		use_side_effect({
			let index = self.index;
			move || {
				if let Some(devotion) = sheet.write().devotions.get_mut(index)
				{
					devotion.action = action();
					devotion.cost = cost.read().clone();
					devotion.description = description.read().clone();
					devotion.dicePool = dicePool.read().clone();
					devotion.disciplines = disciplines.read().clone();
					devotion.name = name.read().clone();
					devotion.result = result.read().clone();
				}
			}
		});
		
		return rect()
			.content(Content::Flex)
			.vertical()
			.spacing(5.0)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.content(Content::Flex)
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Input::new(name)
							.placeholder(t!("vtr2e_devotionName"))
							.width(Size::flex(1.0))
					)

					.child(
						Select::new()
							.selected_item(actionNames.get(selected()).cloned().unwrap_or_default())
							.width(Size::px(150.0))
							
							.child(
								ScrollView::new()
									.height(Size::px(175.0))
									.width(Size::px(150.0))
									
									.children(actionNames.iter().cloned().enumerate().map(|(i, an)| {
										MenuItem::new()
											.selected(selected() == i)
											.on_press({
												let theDisciplineName = an.clone();
												move |_| {
													selected.set(i);
													if let Some(newAction) = CofdAction::iter()
														.find(|v| v.as_ref() == &theDisciplineName)
													{
														action.set(newAction);
													}
												}
											})
											
											.child(an)
									})
							)
					))
					
					.child(
						Input::new(cost)
							.placeholder(t!("vtr2e_devotionCost"))
							.width(Size::flex(0.25))
					)
			)
			
			.child(
				Input::new(description)
					.multiline(true)
					.placeholder(t!("vtr2e_devotionDescription"))
					.width(Size::flex(1.0))
			)

			.child(
				RequiredDisciplinesElement::new(disciplines)
			)
			
			.child(
				Input::new(result)
					.multiline(true)
					.placeholder(t!("vtr2e_devotionResult"))
					.width(Size::flex(1.0))
			)
	}
}

impl KeyExt for Vtr2eDevotionInput
{
	fn key_mut(&mut self) -> &mut DiffKey
	{
		return &mut self.key;
	}
}

impl Vtr2eDevotionInput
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
