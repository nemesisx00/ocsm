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

use crate::components::devotions::input::Vtr2eDevotionInput;
use crate::data::Vtr2eSheet;
use crate::metadata::Vtr2eMetadata;

#[derive(Clone, PartialEq)]
pub struct Vtr2eDevotionsElement;

impl Component for Vtr2eDevotionsElement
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
					
					.child(t!("vtr2e_devotionsLabel"))
					
					.child(
						IconButton::new(lucide::plus())
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress({
								let mut sheet = sheet.clone();
								move |_| sheet.write().devotions.push(Default::default())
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
								move |_| _ = sheet.write().devotions.pop()
							})
					)
			)
			
			.maybe_child((!metadata.read().devotions.is_empty()).then(||
				rect()
					.center()
					.horizontal()
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						GenericSelect::new(
							metadata.read().devotions.clone(),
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
									sheet.write().devotions.push(meta);
								}
							})
					)
			))
			
			.children(
				sheet.read().devotions
					.iter()
					.enumerate()
					.map(|(i, _)| Vtr2eDevotionInput::new(i).key(i))
			);
	}
}

impl Vtr2eDevotionsElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
