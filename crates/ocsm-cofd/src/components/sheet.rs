use components::burger::OcsmMenu;
use data::constants::BorderColor;
use freya::components::{Button, ButtonLayoutThemePartialExt, ScrollView};
use freya::elements::extensions::{ContainerConstraintsExt, ContainerSizeExt,
	DecorationExt, TextStyleExt};
use freya::elements::label::label;
use freya::i18n::t;
use freya::prelude::{Border, BorderAlignment, ChildrenExt, Component,
	ContainerWithContentExt, Content, FontWeight, IntoElement, TextAlign,
	WritableUtils, rect, use_state};
use freya::torin::alignment::Alignment;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

use crate::components::details::CofdDetailsElement;
use crate::components::info::{CofdAspirationsElement, CofdConditionsElement};
use crate::components::inventory::{CofdEquipmentElement, CofdWeaponsElement};
use crate::components::merits::CofdMeritsElement;
use crate::components::skills::CofdSpecialtiesElement;
use crate::components::traits::derived::CofdDerivedTraitsElement;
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
			.expanded()
			.vertical()
			.spacing(10.0)
			
			.child(
				label()
					.font_size(24.0)
					.font_weight(FontWeight::BOLD)
					.min_height(Size::px(32.0))
					.text_align(TextAlign::Center)
					.text(t!("cofd_systemLabel"))
					.width(Size::flex(1.0))
			)
			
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
					.horizontal()
					.main_align(Alignment::SpaceEvenly)
					.spacing(5.0)
					.width(Size::flex(1.0))
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Details))
							.width(tabButtonWidth.clone())
							.child(t!("cofd_tabDetails"))
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Aspirations))
							.width(tabButtonWidth.clone())
							.child(t!("cofd_tabAspirations"))
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Merits))
							.width(tabButtonWidth.clone())
							.child(t!("cofd_tabMerits"))
					)
					
					.child(
						Button::new()
							.cursor(CursorIcon::Pointer)
							.on_press(move |_| currentTab.set(TabNames::Inventory))
							.width(tabButtonWidth.clone())
							.child(t!("cofd_tabInventory"))
					)
			)
			
			.maybe_child((TabNames::Details == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.horizontal()
							.spacing(25.0)
							.width(Size::flex(1.0))
							
							.child(CofdDetailsElement::new())
							.child(CofdDerivedTraitsElement::new())
					)
			))
			
			.maybe_child((TabNames::Aspirations == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.vertical()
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
							.vertical()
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
							.vertical()
							.spacing(15.0)
							.width(Size::flex(1.0))
							
							.child(CofdWeaponsElement::new())
							.child(CofdEquipmentElement::new())
					)
			))
			
			.child(
				OcsmMenu::new()
					.home()
					.newSheet()
					.saveSheet()
			);
	}
}

impl CofdSheetElement
{
	pub fn new() -> Self
	{
		return Self {};
	}
}
