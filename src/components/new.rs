use components::buttons::IconButton;
use data::enums::{ActiveContent, DataChannel};
use data::game::GameSystem;
use freya::components::{Button, ButtonLayoutThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::{Rect, rect};
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Component, Element, FontWeight, IntoElement,
	IntoWritableSetter, TextAlign, WritableSetter, WritableUtils, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::direction::Direction;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

#[derive(Clone, PartialEq)]
pub struct NewSheetElement;

impl Component for NewSheetElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut currentContent = use_radio::<ActiveContent, DataChannel>(DataChannel::ActiveContent);
		
		let buttonPressed = use_state(|| None);
		
		let rows = self.generateRows(buttonPressed.into_writable_setter());
		
		use_side_effect(move || if let Some(game) = buttonPressed()
		{
			currentContent.set(ActiveContent::Game(game));
		});
		
		return rect()
			.cross_align(Alignment::Center)
			.direction(Direction::Vertical)
			.expanded()
			.spacing(10.0)
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.direction(Direction::Horizontal)
					.margin((0.0, 0.0, 10.0, 0.0))
					
					.child(
						IconButton::new(lucide::house())
							.height(Size::px(32.0))
							.innerHeight(Size::px(28.0))
							.innerWidth(Size::px(28.0))
							.width(Size::px(32.0))
							.onPress(move |_| currentContent.set(ActiveContent::Home))
					)
					
					.child(
						label()
							.font_size(24.0)
							.font_weight(FontWeight::BOLD)
							.text_align(TextAlign::Center)
							.text(t!("new_gameSystem"))
							.width(Size::flex(1.0))
					)
			)
			
			.children(rows);
	}
}

impl NewSheetElement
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
	
	fn generateButtonsCofd(&self,
		list: &mut Vec<Element>,
		content: WritableSetter<Option<GameSystem>>
	)
	{
		let splats = vec![
			(t!("cofd_systemLabel"), Some(GameSystem::Cofd)),
			(t!("ctl2e_systemLabel"), None),
			(t!("mta2e_systemLabel"), None),
			(t!("vtr2e_systemLabel"), None),
			(t!("wtf2e_systemLabel"), None),
		];
		
		for (label, game) in splats
		{
			list.push(self.generateButton(
				label,
				game,
				content.clone(),
				game.is_some()
			).into_element());
		}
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
