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
use super::input::ThebanMiracleInput;

#[derive(Clone, PartialEq)]
pub struct ThebanMiraclesElement;

impl Component for ThebanMiraclesElement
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
					
					.child(t!("vtr2e_miraclesLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| sheet.write().miracles.push(Default::default())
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
								move |_| _ = sheet.write().miracles.pop()
							})
					)
			)
			
			.maybe_child((!metadata.read().miracles.is_empty()).then(||
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						GenericSelect::new(
							metadata.read().miracles.clone(),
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
									sheet.write().miracles.push(meta);
								}
							})
					)
			))
			
			.children(
				sheet.read().miracles
					.iter()
					.enumerate()
					.map(|(i, _)| ThebanMiracleInput::new(i).key(i))
			);
	}
}

impl ThebanMiraclesElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
