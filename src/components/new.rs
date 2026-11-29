use components::burger::OcsmMenu;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::state::AppState;
use freya::components::{Button, ButtonLayoutThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, Element, FontWeight, IntoElement, TextAlign,
	WritableSetter, use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

#[derive(Clone, PartialEq)]
pub struct NewSheetElement;

impl Component for NewSheetElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut appState = use_radio::<AppState, DataChannel>(DataChannel::AppState);
		
		let buttonPressed = use_state(|| None);
		
		let mut buttons = vec![];
		generateButtonsCofd(&mut buttons, buttonPressed.clone());
		
		use_side_effect(move || if let Some(game) = buttonPressed()
		{
			appState.write().activate(game);
		});
		
		return rect()
			.cross_align(Alignment::Center)
			.expanded()
			.spacing(10.0)
			.vertical()
			
			.child(
				rect()
					.content(Content::Flex)
					.cross_align(Alignment::Center)
					.horizontal()
					.margin((0.0, 0.0, 10.0, 0.0))
					
					.child(
						label()
							.font_size(24.0)
							.font_weight(FontWeight::BOLD)
							.text_align(TextAlign::Center)
							.text(t!("new_gameSystem"))
							.width(Size::flex(1.0))
					)
			)

			.child(
				rect()
					.content(Content::wrap_spacing(10.0))
					.expanded()
					.horizontal()
					.spacing(10.0)
					
					.children(buttons)
			)
			
			.child(
				OcsmMenu::new()
					.home()
					.loadSheet()
			);
	}
}

impl NewSheetElement
{
	pub fn new() -> impl IntoElement
	{
		return Self {};
	}
}

fn generateButton(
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
		.width(Size::percent(24.0));
}

fn generateButtonsCofd(
	list: &mut Vec<Element>,
	content: impl Into<WritableSetter<Option<GameSystem>>>
)
{
	let content = content.into();
	
	let splats = vec![
		(t!("cofd_systemLabel"), Some(GameSystem::Cofd)),
		(t!("ctl2e_systemLabel"), None),
		(t!("mta2e_systemLabel"), None),
		(t!("vtr2e_systemLabel"), Some(GameSystem::Vtr2e)),
		(t!("wtf2e_systemLabel"), None),
	];
	
	for (label, game) in splats
	{
		list.push(generateButton(
			label,
			game,
			content.clone(),
			game.is_some()
		).into_element());
	}
}
