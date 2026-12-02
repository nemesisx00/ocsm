use cofd::components::{CofdEquipmentElement, CofdMeritsElement,
	CofdSpecialtiesElement, CofdTraitsElement, CofdVehiclesElement,
	CofdWeaponsElement};
use components::burger::OcsmMenu;
use components::input::StringList;
use data::constants::BorderColor;
use data::game::GameSystem;
use freya::components::{Button, ButtonLayoutThemePartialExt, ScrollView};
use freya::elements::extensions::{ChildrenExt, ContainerConstraintsExt,
	ContainerSizeExt, ContainerWithContentExt, DecorationExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Border, BorderAlignment, Component, FontWeight,
	IntoElement, TextAlign, WritableUtils, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;

use crate::components::details::Vtr2eDetailsElement;
use crate::components::disciplines::element::Vtr2eDisciplinesElement;
use crate::components::traits::{Vtr2eDerivedTraitsElement, Vtr2eTrackersElement};
use crate::data::Vtr2eSheet;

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
		let sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let aspirations = sheet.slice_mut_current(|sheet| &mut sheet.aspirations);
		let attributes = sheet.slice_mut_current(|sheet| &mut sheet.attributes);
		let banes = sheet.slice_mut_current(|sheet| &mut sheet.banes);
		let conditions = sheet.slice_mut_current(|sheet| &mut sheet.conditions);
		let equipment = sheet.slice_mut_current(|sheet| &mut sheet.inventory.equipment);
		let merits = sheet.slice_mut_current(|sheet| &mut sheet.merits);
		let miscItems = sheet.slice_mut_current(|sheet| &mut sheet.inventory.miscellaneous);
		let skills = sheet.slice_mut_current(|sheet| &mut sheet.skills);
		let specialties = sheet.slice_mut_current(|sheet| &mut sheet.specialties);
		let vehicles = sheet.slice_mut_current(|sheet| &mut sheet.inventory.vehicles);
		let weapons = sheet.slice_mut_current(|sheet| &mut sheet.inventory.weapons);
		
		let mut currentTab = use_state(|| TabNames::default());
		
		let tabButtonWidth = Size::px(175.0);
		let tabSpacing = 25.0;
		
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
							
							.child(CofdTraitsElement::new(
								attributes,
								skills,
								Vtr2eTrackersElement::new(),
								sheet.read().traitMax())
							)
							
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
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(Vtr2eDetailsElement::new())
									.child(Vtr2eDerivedTraitsElement::new())
							))
							
							.maybe_child((TabNames::Aspirations == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(StringList::new(t!("cofd_aspirationsLabel"), aspirations))
									.child(StringList::new(t!("vtr2e_banesLabel"), banes))
									.child(StringList::new(t!("cofd_conditionsLabel"), conditions))
							))

							.maybe_child((TabNames::Disciplines == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(Vtr2eDisciplinesElement::new())
							))
							
							.maybe_child((TabNames::Merits == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(CofdSpecialtiesElement::new(specialties))
									.child(CofdMeritsElement::new(merits))
							))
							
							.maybe_child((TabNames::Inventory == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(CofdWeaponsElement::new(weapons))
									.child(CofdEquipmentElement::new(equipment))
									.child(CofdVehiclesElement::new(vehicles))
									.child(StringList::new(t!("cofd_inventoryMiscellaneous"), miscItems))
							))
					)
					
					.child(rect().height(Size::px(100.0)))
					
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
