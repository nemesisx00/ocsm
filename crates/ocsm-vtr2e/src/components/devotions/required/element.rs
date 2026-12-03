use std::collections::HashMap;
use std::str::FromStr;

use components::buttons::IconButton;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement};
use freya::radio::Writable;
use freya::torin::content::Content;
use freya::torin::size::Size;
use itertools::Itertools;

use crate::data::DisciplineNames;

use super::input::RequiredDisciplineInput;

#[derive(Clone, PartialEq)]
pub struct RequiredDisciplinesElement
{
	map: Writable<HashMap<String, u64>>,
}

impl Component for RequiredDisciplinesElement
{
	fn render(&self) -> impl IntoElement
	{
		let map = self.map.read()
			.clone()
			.into_iter()
			.sorted_by_key(|(k, _)| DisciplineNames::from_str(k)
				// A ParseError means we've run into a Custom Discipline, so sort it the same as the last name before `None`
				.unwrap_or(DisciplineNames::ThebanSorcery)
			);
		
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
					
					.child(t!("vtr2e_devotionsRequiredLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut map = self.map.clone();
								move |_| _ = map.write().insert(
									DisciplineNames::None.as_ref().to_string(),
									Default::default()
								)
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut map = self.map.clone();
								move |_| {
									let last = map.read().keys().last().cloned();
									if let Some(key) = last
									{
										_ = map.write().remove(&key);
									}
								}
							})
					)
			)

			.child(
				rect()
					.content(Content::wrap_spacing(10.0))
					.horizontal()
					.width(Size::flex(1.0))
					
					.children(map
						.map(|(k, _)| RequiredDisciplineInput::new(k, self.map.clone()))
					)
			);
	}
}

impl RequiredDisciplinesElement
{
	pub fn new(
		requirements: impl Into<Writable<HashMap<String, u64>>>,
	) -> Self
	{
		return Self
		{
			map: requirements.into(),
		};
	}
}
