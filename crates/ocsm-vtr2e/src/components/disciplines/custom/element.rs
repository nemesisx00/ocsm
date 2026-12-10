use components::buttons::IconButton;
use components::select::GenericSelect;
use data::enums::DataChannel;
use data::game::GameSystem;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, KeyExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, IntoElement, use_state};
use freya::radio::use_radio;
use freya::torin::size::Size;

use crate::data::Vtr2eSheet;
use crate::metadata::Vtr2eMetadata;
use super::input::CustomDisciplineInput;

#[derive(Clone, PartialEq)]
pub struct CustomDisciplinesElement;

impl Component for CustomDisciplinesElement
{
	fn render(&self) -> impl IntoElement
	{
		let metadata = use_radio::<Vtr2eMetadata, DataChannel>(DataChannel::Metadata);
		let sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let selectedMetadata = use_state(|| Default::default());
		
		return rect()
			.spacing(25.0)
			.vertical()
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(t!("vtr2e_customDisciplinesLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| sheet.write().customDisciplines.push(Default::default())
							})
					)
					
					.child(
						IconButton::new(lucide::minus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| _ = sheet.write().customDisciplines.pop()
							})
					)
			)
			
			.maybe_child((!metadata.read().disciplines.is_empty()).then(||
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						GenericSelect::new(
							metadata.read().disciplines.clone(),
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
								let mut sheet = sheet.clone();
								move |_| if let Some(meta) = selectedMetadata.read().cloned()
								{
									sheet.write().customDisciplines.push(meta);
								}
							})
					)
			))
			
			.children(
				sheet.read().customDisciplines
					.iter()
					.enumerate()
					.map(|(i, _)| CustomDisciplineInput::new(i).key(i))
			);
	}
}

impl CustomDisciplinesElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
