use components::buttons::IconButton;
use data::constants::{BorderColor, ButtonBackgroundColor};
use data::enums::DataChannel;
use data::state::AppState;
use freya::components::{Button, ImageViewer, Input, InputValidator};
use freya::elements::extensions::{BackgroundExt, ChildrenExt,
	ContainerConstraintsExt, ContainerExt, ContainerPositionExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, EventHandlersExt,
	LayerExt, PressEventData, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::icons::lucide;
use freya::prelude::{Border, BorderAlignment, Component, Event, FontWeight,
	IntoElement, Layer, TextAlign, WritableUtils, use_state};
use freya::radio::use_radio;
use freya::torin::content::Content;
use freya::torin::position::Position;
use freya::torin::size::{Size, SizeFnContext};
use freya::winit::window::CursorIcon;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum AboutTab
{
	#[default]
	Ocsm,
	DarkPack,
}

#[derive(Clone, PartialEq)]
pub struct AboutElement;

impl Component for AboutElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut appState = use_radio::<AppState, DataChannel>(DataChannel::AppState);
		
		let mut currentTab = use_state(|| AboutTab::Ocsm);
		let sourceUrl = use_state(|| "https://github.com/nemesisx00/ocsm".to_string());
		
		// Width plus fixed margin * 2; for some reason, s.parent_margin is 0
		let sizeFunction = |s: SizeFnContext| Some(s.parent + 30.0);// + s.parent_margin);
		
		return rect()
			.background(ButtonBackgroundColor.with_a(128))
			.center()
			.height(Size::func(sizeFunction))
			.layer(Layer::Overlay)
			.position(Position::new_global())
			.width(Size::func(sizeFunction))
			
			.on_press(move |e: Event<PressEventData>| e.stop_propagation())
			
			.child(
				rect()
					.background(ButtonBackgroundColor)
					
					.border(
						Border::new()
							.alignment(BorderAlignment::Center)
							.fill(BorderColor)
							.width(1.0)
					)
					
					.center()
					.corner_radius(15.0)
					.height(Size::percent(50.0))
					.min_height(Size::px(480.0))
					.min_width(Size::px(854.0))
					.padding(15.0)
					.spacing(5.0)
					.vertical()
					.width(Size::percent(50.0))
					
					.child(
						rect()
							.center()
							.horizontal()
							.spacing(15.0)
							.width(Size::Fill)
							
							.child(
								Button::new()
									.cursor(CursorIcon::Pointer)
									.on_press(move |_| currentTab.set_if_modified(AboutTab::Ocsm))
									.child(t!("about_tabOcsm"))
							)
							
							.child(
								Button::new()
									.cursor(CursorIcon::Pointer)
									.on_press(move |_| currentTab.set_if_modified(AboutTab::DarkPack))
									.child(t!("about_tabDarkPack"))
							)
					)
					
					.maybe_child((currentTab() == AboutTab::Ocsm).then(||
						rect()
							.center()
							.height(Size::Fill)
							.spacing(10.0)
							.vertical()
							.width(Size::Fill)
							
							.child(
								label()
									.font_size(40.0)
									.font_weight(FontWeight::BOLD)
									.margin((0.0, 0.0, 30.0, 0.0))
									.text(t!("appTitle"))
									.text_align(TextAlign::Center)
									.width(Size::Fill)
							)
							
							.child(
								label()
									.margin((0.0, 0.0, 20.0, 0.0))
									.text(t!("about_description"))
									.text_align(TextAlign::Justify)
									.width(Size::percent(80.0))
							)
							
							.child(
								rect()
									.center()
									.content(Content::Flex)
									.horizontal()
									.spacing(15.0)
									.width(Size::percent(80.0))
									
									.child(
										label()
											.font_weight(FontWeight::BOLD)
											.text(t!("about_copyright"))
											.text_align(TextAlign::End)
											.width(Size::px(150.0))
									)
									
									.child(
										label()
											.text(t!("about_copyrightText"))
											.width(Size::flex(1.0))
									)
							)
							
							.child(
								rect()
									.center()
									.content(Content::Flex)
									.horizontal()
									.spacing(15.0)
									.width(Size::percent(80.0))
									
									.child(
										label()
											.font_weight(FontWeight::BOLD)
											.text(t!("about_license"))
											.text_align(TextAlign::End)
											.width(Size::px(150.0))
									)
									
									.child(
										label()
											.text(t!("about_licenseText"))
											.width(Size::flex(1.0))
									)
							)
							
							.child(
								rect()
									.center()
									.content(Content::Flex)
									.horizontal()
									.spacing(15.0)
									.width(Size::percent(80.0))

									.child(
										label()
											.font_weight(FontWeight::BOLD)
											.text(t!("about_sourceUrl"))
											.text_align(TextAlign::End)
											.width(Size::px(150.0))
									)
									
									.child(
										// Input rather than label so the user can copy/paste it
										Input::new(sourceUrl)
											.width(Size::flex(1.0))
											.on_validate(|validator: InputValidator| validator.set_valid(false))
									)
							)
					))
					
					.maybe_child((currentTab() == AboutTab::DarkPack).then(||
						rect()
							.center()
							.height(Size::Fill)
							.spacing(40.0)
							.vertical()
							.width(Size::Fill)
							
							.child(
								ImageViewer::new((
									"dark-pack-logo",
									include_bytes!("../../assets/darkpack/DarkPack_Logo_Color.png")
								))
									.height(Size::px(256.0))
									.width(Size::px(256.0))
							)
							
							.child(
								label()
									.text(t!("darkpack_disclaimer"))
									.text_align(TextAlign::Justify)
									.width(Size::percent(90.0))
							)
					))
					
					.child(
						IconButton::new(lucide::x())
							.position(
								Position::new_absolute()
									.right(0.0)
									.top(0.0)
							)
							.height(Size::px(32.0))
							.innerHeight(Size::px(32.0))
							.innerWidth(Size::px(32.0))
							.width(Size::px(32.0))
							.onPress(move |_| appState.write().showAbout = false)
					)
			)
	}
}

impl AboutElement
{
	pub fn new() -> Self
	{
		return Self {}
	}
}
