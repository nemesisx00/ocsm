use components::buttons::IconButton;
use components::select::GenericSelect;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::traits::CharacterSheet;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement, use_state};
use freya::radio::{RadioSliceMut, use_radio};
use freya::torin::size::Size;

use crate::data::Merit;
use crate::metadata::MetadataContainer;
use super::input::CofdMeritInput;

#[derive(Clone, PartialEq)]
pub struct CofdMeritsElement<T: CharacterSheet + PartialEq + 'static>
{
	list: RadioSliceMut<T, Vec<Merit>, GameSystem>,
}

impl<T: CharacterSheet + PartialEq + 'static> Component for CofdMeritsElement<T>
{
	fn render(&self) -> impl IntoElement
	{
		let metadata = use_radio::<MetadataContainer, DataChannel>(DataChannel::Metadata);
		
		let list = self.list.read()
			.clone()
			.into_iter()
			.enumerate();
		
		let selectedMerit = use_state(|| Default::default());
		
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
			
			.maybe_child((!metadata.read().merits.is_empty()).then(||
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						GenericSelect::new(
							metadata.read().merits.clone(),
							selectedMerit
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
								move |_| if let Some(merit) = selectedMerit.read().cloned()
								{
									list.write().push(merit);
								}
							})
					)
			))
			
			.children(list
				.map(|(i, _)| CofdMeritInput::new(i, self.list.clone()).key(i))
			);
	}
}

impl<T: CharacterSheet + PartialEq + 'static> CofdMeritsElement<T>
{
	pub fn new(
		merits: impl Into<RadioSliceMut<T, Vec<Merit>, GameSystem>>,
	) -> Self
	{
		return Self
		{
			list: merits.into(),
		};
	}
}
