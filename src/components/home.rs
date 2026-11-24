use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use freya::components::{Button, ButtonLayoutThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, TextStyleExt};
use freya::elements::rect::{Rect, rect};
use freya::prelude::{Component, Element, FontWeight, IntoElement,
	IntoWritableSetter, WritableSetter, WritableUtils, use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

#[derive(Clone, PartialEq)]
pub struct HomeElement;

impl Component for HomeElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut currentContent = use_radio::<ActiveContent, DataChannel>(DataChannel::ActiveContent);
		
		let buttonPressed = use_state(|| None);
		
		let rows = self.generateRows(buttonPressed.into_writable_setter());
		
		use_side_effect(move || {
			if let Some(game) = buttonPressed()
			{
				currentContent.set(ActiveContent::Game(game));
			}
		});
		
		return rect()
			.cross_align(Alignment::Center)
			.direction(Direction::Vertical)
			.expanded()
			.spacing(10.0)
			
			.child(
				rect()
					.direction(Direction::Horizontal)
					.center()
					.child("Game System")
					.font_size(24.0)
					.font_weight(FontWeight::BOLD)
					.margin((0.0, 0.0, 10.0, 0.0))
			)

			.children(rows)
		;
	}
}

impl HomeElement
{
	pub fn new() -> impl IntoElement
	{
		return Self {};
	}
	
	fn generateButton(&self,
		label: impl Into<String>,
		game: Option<GameSystem>,
		content: WritableSetter<Option<GameSystem>>,
		enabled: impl Into<bool>
	) -> Button
	{
		return Button::new()
			.enabled(enabled)
			.cursor(Some(CursorIcon::Pointer))
			.child(label.into())
			.on_press({
				let mut content = content;
				move |_| content.set(game)
			})
			.width(Size::flex(1.0));
	}
	
	fn generateButtonsCofd(&self, list: &mut Vec<Element>, content: WritableSetter<Option<GameSystem>>)
	{
		list.push(
			self.generateButton(
				"Chronicles of Darkness",
				Some(GameSystem::Cofd),
				content.clone(),
				true
			)
				.into_element()
		);
		
		list.push(
			self.generateButton(
				"Changeling: The Lost",
					None,
					content.clone(),
					false
			)
				.into_element()
		);
		
		list.push(
			self.generateButton(
				"Mage: The Awakening",
				None,
				content.clone(),
				false
			)
				.into_element()
		);
		
		list.push(
			self.generateButton(
				"Vampire: The Requiem",
				None,
				content.clone(),
				false
			)
				.into_element()
		);
		
		list.push(
			self.generateButton(
				"Werewolf: The Forsaken",
				None,
				content.clone(),
				false
			)
				.into_element()
		);
	}
	
	fn generateRows(&self, content: WritableSetter<Option<GameSystem>>) -> Vec<Rect>
	{
		let mut buttons = vec![];
		self.generateButtonsCofd(&mut buttons, content);
		
		let fill = buttons.len() % 4;
		if fill > 0
		{
			for _ in 0..4-fill
			{
				buttons.push(rect().width(Size::flex(1.0)).into_element());
			}
		}
		
		let mut rows = vec![];
		let mut row = rect()
			.content(Content::Flex)
			.direction(Direction::Horizontal)
			.spacing(10.0);
		
		for (i, button) in buttons.iter().enumerate()
		{
			if i > 0 && i % 4 == 0
			{
				rows.push(row.clone());
				row = rect()
					.content(Content::Flex)
					.direction(Direction::Horizontal)
					.spacing(10.0);
			}
			
			row = row.child(button.clone());
		}
		rows.push(row.clone());
		
		return rows;
	}
}
