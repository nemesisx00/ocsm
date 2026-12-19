use components::burger::OcsmMenu;
use components::input::StringList;
use data::constants::BorderColor;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::io::{loadFromAppData, saveToAppData};
use freya::components::{Button, ButtonLayoutThemePartialExt, ScrollView,
	define_theme, get_theme};
use freya::elements::extensions::{BackgroundExt, ContainerConstraintsExt,
	ContainerSizeExt, DecorationExt, TextStyleExt};
use freya::elements::label::label;
use freya::i18n::t;
use freya::prelude::{Border, BorderAlignment, ChildrenExt, Color, Component,
	ContainerWithContentExt, Content, FontWeight, IntoElement, TextAlign,
	WritableUtils, rect, use_side_effect, use_state};
use freya::radio::{use_init_radio_station, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;
use tracing::{error, info};

use crate::components::details::CofdDetailsElement;
use crate::components::inventory::{CofdEquipmentElement, CofdVehiclesElement,
	CofdWeaponsElement};
use crate::components::merits::CofdMeritsElement;
use crate::components::skills::CofdSpecialtiesElement;
use crate::components::traits::derived::CofdDerivedTraitsElement;
use crate::components::traits::element::CofdTraitsElement;
use crate::components::traits::trackers::CofdTrackersElement;
use crate::data::CofdSheet;
use crate::metadata::CofdMetadata;

define_theme!
{
    %[component]
    pub CofdSheetElement
    {
        %[fields]
        accent: Color,
        background: Color,
        color: Color,
        dotColor: Color,
        dotFill: Color,
    }
}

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
pub struct CofdSheetElement
{
	theme: Option<CofdSheetElementThemePartial>,
}

impl Component for CofdSheetElement
{
	fn render(&self) -> impl IntoElement
	{
		use_init_radio_station::<CofdMetadata, DataChannel>(|| match loadFromAppData::<CofdMetadata>(CofdMetadata::FileName)
		{
			Err(e) => {
				error!("Error loading Cofd metadata from file: {:?}", e);
				Default::default()
			}
			
			Ok(container) => container,
		});
		
		let metadata = use_radio::<CofdMetadata, DataChannel>(DataChannel::Metadata);
		let sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let metadataEquipment = metadata.slice_mut_current(|md| &mut md.equipment);
		let metadataMerits = metadata.slice_mut_current(|md| &mut md.merits);
		let metadataVehicles = metadata.slice_mut_current(|md| &mut md.vehicles);
		let metadataWeapons = metadata.slice_mut_current(|md| &mut md.weapons);
		
		let aspirations = sheet.slice_mut_current(|sheet| &mut sheet.aspirations);
		let attributes = sheet.slice_mut_current(|sheet| &mut sheet.attributes);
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
		let bottomSpacerHeight = Size::px(100.0);
		
		let CofdSheetElementTheme
		{
			accent,
            background,
            color,
            dotColor,
            dotFill,
        } = get_theme!(&self.theme, CofdSheetElementThemePreference, "cofd_sheet_element");
		
		use_side_effect(move || match saveToAppData::<CofdMetadata>(
			CofdMetadata::FileName,
			metadata.read().clone()
		)
		{
			Err(e) => error!("Error saving Cofd metadata to file: {:?}", e),
			Ok(_) => info!("Saved Cofd metadata to file"),
		});
		
		return rect()
			.background(background)
			.color(color)
			.content(Content::Flex)
			.expanded()
			.vertical()
			.spacing(10.0)
			
			.child(
				label()
					.color(accent)
					.font_size(24.0)
					.font_weight(FontWeight::BOLD)
					.min_height(Size::px(32.0))
					.text_align(TextAlign::Center)
					.text(t!("cofd_systemLabel"))
					.width(Size::flex(1.0))
			)
			
			.child(
				CofdTraitsElement::new(
					attributes,
					skills,
					CofdTrackersElement::new(),
					sheet.read().traitMax(),
				)
					.dotColor(dotColor)
					.dotFill(dotFill)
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
							.spacing(tabSpacing)
							.width(Size::flex(1.0))
							
							.child(CofdDetailsElement::new())
							.child(CofdDerivedTraitsElement::new())
							
							.child(rect().height(bottomSpacerHeight.clone()))
					)
			))
			
			.maybe_child((TabNames::Aspirations == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.vertical()
							.spacing(tabSpacing)
							.width(Size::flex(1.0))
							
							.child(StringList::new(t!("cofd_aspirationsLabel"), aspirations))
							.child(StringList::new(t!("cofd_conditionsLabel"), conditions))
							
							.child(rect().height(bottomSpacerHeight.clone()))
					)
			))
			
			.maybe_child((TabNames::Merits == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.vertical()
							.spacing(tabSpacing)
							.width(Size::flex(1.0))
							
							.child(CofdSpecialtiesElement::new(specialties))
							
							.child(
								CofdMeritsElement::new(merits, metadataMerits, None)
									.color(dotColor)
									.fill(dotFill)
							)
							
							.child(rect().height(bottomSpacerHeight.clone()))
					)
			))
			
			.maybe_child((TabNames::Inventory == currentTab()).then(||
				ScrollView::new()
					.child(
						rect()
							.content(Content::Flex)
							.vertical()
							.spacing(tabSpacing)
							.width(Size::flex(1.0))
							
							.child(CofdWeaponsElement::new(weapons, metadataWeapons, None))
							.child(CofdEquipmentElement::new(equipment, metadataEquipment, None))
							.child(CofdVehiclesElement::new(vehicles, metadataVehicles, None))
							.child(StringList::new(t!("cofd_inventoryMiscellaneous"), miscItems))
							
							.child(rect().height(bottomSpacerHeight))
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
	pub const ThemeKey: &str = "cofd_sheet_element";
	
	pub fn new() -> Self
	{
		return Self
		{
			theme: None,
		};
	}
}
