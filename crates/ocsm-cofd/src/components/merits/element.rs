use components::buttons::IconButton;
use components::select::GenericSelect;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::traits::{CharacterSheet, MetadataContainer};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Color, Component, IntoElement, use_state};
use freya::radio::RadioSliceMut;
use freya::torin::size::Size;

use crate::data::Merit;
use super::input::CofdMeritInput;

#[derive(Clone, PartialEq)]
pub struct CofdMeritsElement<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
>
{
	list: RadioSliceMut<T, Vec<Merit>, GameSystem>,
	cofdMetadata: Option<Vec<Merit>>,
	color: Option<Color>,
	fill: Option<Color>,
	metadata: RadioSliceMut<M, Vec<Merit>, DataChannel>,
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> Component for CofdMeritsElement<T, M>
{
	fn render(&self) -> impl IntoElement
	{
		let list = self.list.read()
			.clone()
			.into_iter()
			.enumerate();
		
		let selectedMetadata = use_state(|| Default::default());
		
		let mut mergedMetadata = self.metadata.read().cloned();
		if let Some(metadata) = self.cofdMetadata.clone()
		{
			let mut temp = metadata;
			mergedMetadata.append(&mut temp);
		}
		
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
					
					.child(t!("cofd_meritsLabel"))
					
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
			
			.maybe_child((!mergedMetadata.is_empty()).then(||
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						GenericSelect::new(
							mergedMetadata,
							selectedMetadata
						)
					)
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							
							.onPress({
								let mut list = self.list.clone();
								move |_| if let Some(merit) = selectedMetadata.read().cloned()
								{
									list.write().push(merit);
								}
							})
					)
			))
			
			.children(list
				.map(|(i, _)| {
					CofdMeritInput::new(
						i,
						self.list.clone(),
						self.metadata.clone(),
					)
						.color(self.color)
						.fill(self.fill)
						.key(i)
				})
			);
	}
}

impl<
	T: CharacterSheet + PartialEq + 'static,
	M: MetadataContainer + PartialEq + 'static
> CofdMeritsElement<T, M>
{
	pub fn new(
		merits: impl Into<RadioSliceMut<T, Vec<Merit>, GameSystem>>,
		metadata: impl Into<RadioSliceMut<M, Vec<Merit>, DataChannel>>,
		cofdMetadata: impl Into<Option<Vec<Merit>>>,
	) -> Self
	{
		return Self
		{
			list: merits.into(),
			cofdMetadata: cofdMetadata.into(),
			color: None,
			fill: None,
			metadata: metadata.into(),
		};
	}
	
	pub fn color(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.color = value.into();
		return self;
	}
	
	pub fn fill(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.fill = value.into();
		return self;
	}
}
