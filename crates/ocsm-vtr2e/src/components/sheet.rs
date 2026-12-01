use components::burger::OcsmMenu;
use data::constants::BorderColor;
use freya::components::{Button, ButtonLayoutThemePartialExt, ScrollView};
use freya::elements::extensions::{ChildrenExt, ContainerConstraintsExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Border, BorderAlignment, Component, FontWeight,
	IntoElement, TextAlign, WritableUtils, use_state};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

use crate::components::details::Vtr2eDetailsElement;
use crate::components::disciplines::element::Vtr2eDisciplinesElement;
use crate::components::info::{Vtr2eAspirationsElement, Vtr2eBanesElement,
	Vtr2eConditionsElement};
use crate::components::inventory::{Vtr2eEquipmentElement, Vtr2eWeaponsElement};
use crate::components::merits::Vtr2eMeritsElement;
use crate::components::skills::Vtr2eSpecialtiesElement;
use crate::components::traits::{Vtr2eDerivedTraitsElement, Vtr2eTraitsElement};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum TabNames
{
	Aspirations,
	#[default]
	Details,
	Disciplines,
	Inventory,
	Merits,
}

#[derive(Clone, PartialEq)]
pub struct Vtr2eSheetElement;

impl Component for Vtr2eSheetElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut currentTab = use_state(|| TabNames::default());
		
		let tabButtonWidth = Size::px(175.0);
		
		return rect()
			.content(Content::Flex)
			.expanded()
			.vertical()
			
			.child(
				ScrollView::new()
					.child(
						rect()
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
							
							.child(Vtr2eTraitsElement::new())
							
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
									.width(Size::flex(1.0))
									
									.child(
										Button::new()
											.cursor(CursorIcon::Pointer)
											.on_press(move |_| currentTab.set(TabNames::Details))
											.width(tabButtonWidth.clone())
											.child(t!("vtr2e_tabDetails"))
									)
									
									.child(
										Button::new()
											.cursor(CursorIcon::Pointer)
											.on_press(move |_| currentTab.set(TabNames::Aspirations))
											.width(tabButtonWidth.clone())
											.child(t!("vtr2e_tabAspirations"))
									)
									
									.child(
										Button::new()
											.cursor(CursorIcon::Pointer)
											.on_press(move |_| currentTab.set(TabNames::Disciplines))
											.width(tabButtonWidth.clone())
											.child(t!("vtr2e_tabDisciplines"))
									)
									
									.child(
										Button::new()
											.cursor(CursorIcon::Pointer)
											.on_press(move |_| currentTab.set(TabNames::Merits))
											.width(tabButtonWidth.clone())
											.child(t!("vtr2e_tabMerits"))
									)
									
									.child(
										Button::new()
											.cursor(CursorIcon::Pointer)
											.on_press(move |_| currentTab.set(TabNames::Inventory))
											.width(tabButtonWidth.clone())
											.child(t!("vtr2e_tabInventory"))
									)
							)
							
							.maybe_child((TabNames::Details == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.horizontal()
									.spacing(25.0)
									.width(Size::flex(1.0))
									
									.child(Vtr2eDetailsElement::new())
									.child(Vtr2eDerivedTraitsElement::new())
							))
							
							.maybe_child((TabNames::Aspirations == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(15.0)
									.width(Size::flex(1.0))
									
									.child(Vtr2eAspirationsElement::new())
									.child(Vtr2eBanesElement::new())
									.child(Vtr2eConditionsElement::new())
							))

							.maybe_child((TabNames::Disciplines == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(15.0)
									.width(Size::flex(1.0))
									
									.child(Vtr2eDisciplinesElement::new())
							))
							
							.maybe_child((TabNames::Merits == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(15.0)
									.width(Size::flex(1.0))
											
									.child(Vtr2eSpecialtiesElement::new())
									.child(Vtr2eMeritsElement::new())
							))
							
							.maybe_child((TabNames::Inventory == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(15.0)
									.width(Size::flex(1.0))
											
									.child(Vtr2eWeaponsElement::new())
									.child(Vtr2eEquipmentElement::new())
							))
					)
					
					.child(
						OcsmMenu::new()
							.home()
							.newSheet()
							.saveSheet()
					)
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
