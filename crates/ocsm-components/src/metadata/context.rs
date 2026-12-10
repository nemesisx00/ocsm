use freya::components::{Menu, MenuButton};
use freya::elements::extensions::{ChildrenExt, ContainerConstraintsExt,
	TextStyleExt};
use freya::elements::label::label;
use freya::i18n::t;
use freya::prelude::{TextAlign, WritableSetter};
use freya::torin::size::Size;

pub struct MetadataContextMenu;

impl MetadataContextMenu
{
	pub fn generate(
		isAlreadyMetadata: impl Into<bool>,
		removeFromMetadata: impl Into<WritableSetter<bool>>,
		saveToMetadata: impl Into<WritableSetter<bool>>,
	) -> Menu
	{
		let isAlreadyMetadata = isAlreadyMetadata.into();
		let mut removeFromMetadata = removeFromMetadata.into();
		let mut saveToMetadata = saveToMetadata.into();
		
		return Menu::new()
			
			.maybe_child((!isAlreadyMetadata).then(||
				MenuButton::new()
					.on_press(move |_| saveToMetadata.set_if_modified(true))
					.child(
						label()
							.text(t!("metadata_save"))
							.text_align(TextAlign::Center)
							.min_width(Size::px(150.0))
					)
			))
			
			.maybe_child(isAlreadyMetadata.then(||
				MenuButton::new()
					.on_press(move |_| removeFromMetadata.set_if_modified(true))
					.child(
						label()
							.text(t!("metadata_remove"))
							.text_align(TextAlign::Center)
							.min_width(Size::px(150.0))
					)
			));
	}
}
