use data::constants::BorderColor;
use freya::components::{Button, ButtonLayoutThemePartialExt, ScrollView};
use freya::elements::extensions::{ContainerSizeExt, DecorationExt};
use freya::prelude::{Border, BorderAlignment, ChildrenExt, Component,
	ContainerWithContentExt, Content, Direction, IntoElement, WritableUtils, rect,
	use_state};
use freya::torin::alignment::Alignment;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;
use crate::components::details::CofdDetailsElement;
use crate::components::info::{CofdAspirationsElement, CofdConditionsElement};
use crate::components::inventory::{CofdEquipmentElement, CofdWeaponsElement};
use crate::components::merits::CofdMeritsElement;
use crate::components::skills::CofdSpecialtiesElement;
use crate::components::traits::derived::CofdDerivedTraits;
use crate::components::traits::element::CofdTraitsElement;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum TabNames
{
	Aspirations,
	#[default]
	Details,
	Inventory,
	Merits,
}

#[derive(Clone, PartialEq)]
pub struct CofdSheetElement;

impl Component for CofdSheetElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut currentTab = use_state(|| TabNames::default());

		let tabButtonWidth = Size::px(175.0);
		
		return rect()
			.content(Content::Flex)
			.direction(Direction::Vertical)
			.main_align(Alignment::Center)
			.spacing(10.0)
			
			.child(CofdTraitsElement::new())
			
			.child(
				rect()
					.border(Some(Border::new()
						.alignment(BorderAlignment::Center)
						.fill(BorderColor)
						.width(0.25)
					))
					.height(Size::px(1.0))
					.width(Size::flex(1.0))
			)
			
			.child(
				rect()
					.content(Content::Flex)
					.direction(Direction::Horizontal)
					.main_align(Alignment::Center)
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Details))
							.width(tabButtonWidth.clone())
							.child("Details")
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Aspirations))
							.width(tabButtonWidth.clone())
							.child("Aspirations")
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Merits))
							.width(tabButtonWidth.clone())
							.child("Merits & Specialties")
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Inventory))
							.width(tabButtonWidth.clone())
							.child("Inventory")
					)
			)
			
			.maybe_child((TabNames::Details == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.direction(Direction::Horizontal)
							.spacing(25.0)
							.width(Size::flex(1.0))
							
							.child(CofdDetailsElement::new())
							.child(CofdDerivedTraits::new())
					)
			))
			
			.maybe_child((TabNames::Aspirations == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.direction(Direction::Vertical)
							.spacing(15.0)
							.width(Size::flex(1.0))
							
							.child(CofdAspirationsElement::new())
							.child(CofdConditionsElement::new())
					)
			))
			
			.maybe_child((TabNames::Merits == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.direction(Direction::Vertical)
							.spacing(15.0)
							.width(Size::flex(1.0))
							
							.child(CofdSpecialtiesElement::new())
							.child(CofdMeritsElement::new())
					)
			))
			
			.maybe_child((TabNames::Inventory == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.direction(Direction::Vertical)
							.spacing(15.0)
							.width(Size::flex(1.0))
							
							.child(CofdWeaponsElement::new())
							.child(CofdEquipmentElement::new())
					)
			));
	}
}

impl CofdSheetElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
