use data::constants::BorderColor;
use freya::elements::extensions::{ContainerSizeExt, DecorationExt};
use freya::elements::rect::rect;
use freya::prelude::{Border, BorderAlignment, Color, Component, IntoElement};
use freya::torin::size::Size;

#[derive(Clone, PartialEq)]
pub struct Separator
{
	color: Color,
	width: Size,
}

impl Component for Separator
{
	fn render(&self) -> impl IntoElement
	{
		return rect()
			.border(Some(Border::new()
				.alignment(BorderAlignment::Center)
				.fill(self.color)
				.width(0.25)
			))
			.height(Size::px(1.0))
			.width(self.width.clone())
	}
}

impl Separator
{
	pub fn new() -> Self
	{
		return Self
		{
			color: BorderColor,
			width: Default::default(),
		}
	}

	pub fn color(mut self, color: impl Into<Color>) -> Self
	{
		self.color = color.into();
		return self;
	}

	pub fn width(mut self, width: impl Into<Size>) -> Self
	{
		self.width = width.into();
		return self;
	}
}
