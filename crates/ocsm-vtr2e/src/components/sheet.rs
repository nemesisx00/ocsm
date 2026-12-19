use cofd::components::{CofdEquipmentElement, CofdMeritsElement,
	CofdSpecialtiesElement, CofdTraitsElement, CofdVehiclesElement,
	CofdWeaponsElement};
use cofd::metadata::CofdMetadata;
use components::burger::OcsmMenu;
use components::input::StringList;
use components::separator::Separator;
use data::enums::DataChannel;
use data::game::GameSystem;
use data::io::{loadFromAppData, saveToAppData};
use freya::components::{Button, ButtonLayoutThemePartialExt, ScrollView,
	define_theme, get_theme};
use freya::elements::extensions::{BackgroundExt, ChildrenExt,
	ContainerConstraintsExt, ContainerSizeExt, ContainerWithContentExt,
	TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Color, Component, FontWeight, IntoElement, TextAlign,
	WritableUtils, use_side_effect, use_state};
use freya::radio::{use_init_radio_station, use_radio};
use freya::torin::alignment::Alignment;
use freya::torin::content::Content;
use freya::torin::size::Size;
use freya::winit::window::CursorIcon;
use tracing::{error, info};

use crate::components::details::Vtr2eDetailsElement;
use crate::components::devotions::element::Vtr2eDevotionsElement;
use crate::components::disciplines::custom::element::CustomDisciplinesElement;
use crate::components::disciplines::element::DisciplinesElement;
use crate::components::rituals::miracles::element::ThebanMiraclesElement;
use crate::components::rituals::rites::element::CruacRitesElement;
use crate::components::traits::{DerivedTraitsElement, TrackersElement};
use crate::data::{DisciplineNames, Vtr2eSheet};
use crate::metadata::Vtr2eMetadata;

define_theme!
{
    %[component]
    pub Vtr2eSheetElement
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
	Disciplines,
	Inventory,
	Merits,
}

#[derive(Clone, PartialEq)]
pub struct Vtr2eSheetElement
{
	theme: Option<Vtr2eSheetElementThemePartial>,
}

impl Component for Vtr2eSheetElement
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
		
		use_init_radio_station::<Vtr2eMetadata, DataChannel>(|| match loadFromAppData::<Vtr2eMetadata>(Vtr2eMetadata::FileName)
		{
			Err(e) => {
				error!("Error loading Cofd metadata from file: {:?}", e);
				Default::default()
			}
			
			Ok(container) => container,
		});
		
		let cofdMetadata = use_radio::<CofdMetadata, DataChannel>(DataChannel::Metadata);
		let metadata = use_radio::<Vtr2eMetadata, DataChannel>(DataChannel::Metadata);
		let sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);
		
		let cofdEquipment = cofdMetadata.read().equipment.clone();
		let cofdMerits = cofdMetadata.read().merits.clone();
		let cofdVehicles = cofdMetadata.read().vehicles.clone();
		let cofdWeapons = cofdMetadata.read().weapons.clone();
		
		let metadataEquipment = metadata.slice_mut_current(|md| &mut md.equipment);
		let metadataMerits = metadata.slice_mut_current(|md| &mut md.merits);
		let metadataVehicles = metadata.slice_mut_current(|md| &mut md.vehicles);
		let metadataWeapons = metadata.slice_mut_current(|md| &mut md.weapons);
		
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
		
		let hasCruacRites = sheet.read().disciplines.iter()
			.find(|d| d.name == DisciplineNames::Crúac && d.value > 0)
			.is_some();
		
		let hasThebanMiracles = sheet.read().disciplines.iter()
			.find(|d| d.name == DisciplineNames::ThebanSorcery && d.value > 0)
			.is_some();
		
		let Vtr2eSheetElementTheme
		{
			accent,
            background,
            color,
            dotColor,
            dotFill,
        } = get_theme!(&self.theme, Vtr2eSheetElementThemePreference, "vtr2e_sheet_element");
		
		use_side_effect(move || match saveToAppData::<Vtr2eMetadata>(
			Vtr2eMetadata::FileName,
			metadata.read().clone()
		)
		{
			Err(e) => error!("Error saving Vtr2e metadata to file: {:?}", e),
			Ok(_) => info!("Saved Vtr2e metadata to file"),
		});
		
		return rect()
			.background(background)
			.color(color)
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
									.color(accent)
									.font_size(24.0)
									.font_weight(FontWeight::BOLD)
									.min_height(Size::px(32.0))
									.text_align(TextAlign::Center)
									.text(t!("vtr2e_systemLabel"))
									.width(Size::flex(1.0))
							)
							
							.child(
								CofdTraitsElement::new(
									attributes,
									skills,
									TrackersElement::new(),
									sheet.read().traitMax(),
								)
									.dotColor(dotColor)
									.dotFill(dotFill)
							)
							
							.child(Separator::new().width(Size::flex(1.0)))
							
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
									.child(DerivedTraitsElement::new())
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
									
									.child(DisciplinesElement::new())
									.child(Separator::new().width(Size::flex(1.0)))
									.child(CustomDisciplinesElement::new())
									.child(Separator::new().width(Size::flex(1.0)))
									.child(Vtr2eDevotionsElement::new())
									.child(Separator::new().width(Size::flex(1.0)))
									
									.maybe_child(hasCruacRites.then(|| CruacRitesElement::new()))
									
									.maybe_child((hasCruacRites && hasThebanMiracles).then(||
										Separator::new().width(Size::flex(1.0))
									))
									
									.maybe_child(hasThebanMiracles.then(|| ThebanMiraclesElement::new()))
							))
							
							.maybe_child((TabNames::Merits == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(CofdSpecialtiesElement::new(specialties))
									
									.child(
										CofdMeritsElement::new(merits, metadataMerits, cofdMerits)
											.color(dotColor)
											.fill(dotFill)
									)
							))
							
							.maybe_child((TabNames::Inventory == currentTab()).then(||
								rect()
									.content(Content::Flex)
									.vertical()
									.spacing(tabSpacing)
									.width(Size::flex(1.0))
									
									.child(CofdWeaponsElement::new(weapons, metadataWeapons, Some(cofdWeapons)))
									.child(CofdEquipmentElement::new(equipment, metadataEquipment, Some(cofdEquipment)))
									.child(CofdVehiclesElement::new(vehicles, metadataVehicles, Some(cofdVehicles)))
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
	pub const ThemeKey: &str = "vtr2e_sheet_element";
	
	pub fn new() -> Self
	{
		return Self
		{
			theme: None,
		};
	}
}
