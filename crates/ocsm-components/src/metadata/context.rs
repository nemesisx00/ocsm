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
		updateMetadata: impl Into<WritableSetter<bool>>,
	) -> Menu
	{
		let isAlreadyMetadata = isAlreadyMetadata.into();
		let mut updateMetadata = updateMetadata.into();
		
		return Menu::new()
			
			.child(
				MenuButton::new()
					.on_press(move |_| updateMetadata.set_if_modified(true))
					.child(
						label()
							.text(match isAlreadyMetadata
							{
								false => t!("metadata_save"),
								true => t!("metadata_remove"),
							})
							.text_align(TextAlign::Center)
							.min_width(Size::px(150.0))
					)
			);
	}
}
