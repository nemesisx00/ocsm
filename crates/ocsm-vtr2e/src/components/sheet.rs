use components::burger::OcsmMenu;
use freya::elements::extensions::{ChildrenExt, ContainerConstraintsExt,
	ContainerSizeExt, ContainerWithContentExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, FontWeight, IntoElement, TextAlign};
use freya::torin::content::Content;
use freya::torin::size::Size;

#[derive(Clone, PartialEq)]
pub struct Vtr2eSheetElement;

impl Component for Vtr2eSheetElement
{
	fn render(&self) -> impl IntoElement
	{
		return rect()
			.content(Content::Flex)
			.expanded()
			.vertical()
			.spacing(10.0)
			
			.child(
				label()
					.font_size(24.0)
					.font_weight(FontWeight::BOLD)
					.min_height(Size::px(32.0))
					.text_align(TextAlign::Center)
					.text(t!("vtr2e_systemLabel"))
					.width(Size::flex(1.0))
			)
			
			.child(
				OcsmMenu::new()
					.home()
					.newSheet()
					.saveSheet()
			);
	}
}

impl Vtr2eSheetElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
