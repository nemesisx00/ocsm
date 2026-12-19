use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::get_theme;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt, TextStyleExt};
use freya::elements::label::label;
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, TextAlign, WritableUtils,
	use_side_effect, use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::size::Size;

use crate::components::{Vtr2eSheetElementTheme, Vtr2eSheetElementThemePartial,
	Vtr2eSheetElementThemePreference};
use crate::data::Vtr2eSheet;

#[derive(Clone, PartialEq)]
pub struct TrackersElement
{
	theme: Option<Vtr2eSheetElementThemePartial>,
}

impl Component for TrackersElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<Vtr2eSheet, GameSystem>(GameSystem::Vtr2e);

		let bloodPotency = use_state(|| StatefulValue::from(sheet.read().bloodPotency));
		let health = use_state(|| sheet.read().health);
		let mut healthMax = use_state(|| sheet.read().calculateMaxHealth());
		let humanity = use_state(|| StatefulValue::from(sheet.read().humanity));
		let vitae = use_state(|| StatefulValue::from(sheet.read().vitae));
		let mut vitaeMax = use_state(|| sheet.read().maxVitae().0);
		let willpower = use_state(|| StatefulValue::from(sheet.read().willpower));
		let mut willpowerMax = use_state(|| sheet.read().calculateMaxWillpower());
		
		let Vtr2eSheetElementTheme
		{
			accent: _accent,
            background: _background,
            color: _color,
            dotColor,
            dotFill,
        } = get_theme!(&self.theme, Vtr2eSheetElementThemePreference, "vtr2e_sheet_element");
		
		use_side_effect(move || healthMax.set_if_modified(sheet.read().calculateMaxHealth()));
		use_side_effect(move || vitaeMax.set_if_modified(sheet.read().maxVitae().0));
		use_side_effect(move || willpowerMax.set_if_modified(sheet.read().calculateMaxWillpower()));
		
		use_side_effect(move || {
			sheet.write().bloodPotency = bloodPotency().one;
			sheet.write().health = health();
			sheet.write().humanity = humanity().one;
			sheet.write().vitae = vitae().one;
			sheet.write().willpower = willpower().one;
		});
		
		let buttonsPerRow = 10u64;
		let fixedMax = 10u64;
		
		return rect()
			.horizontal()
			.main_align(Alignment::SpaceEvenly)
			.width(Size::Fill)
			
			.child(
				rect()
					.main_align(Alignment::SpaceBetween)
					.spacing(10.0)
					.vertical()
					.width(Size::percent(33.0))
					
					.child(
						rect()
							.vertical()
							.spacing(5.0)
							.width(Size::Fill)
							
							.child(
								label()
									.text(t!("vtr2e_health"))
									.text_align(TextAlign::Center)
									.width(Size::Fill)
							)
							
							.child(
								StatefulTrack::new(health)
									.buttonsPerRow(buttonsPerRow)
									.color(dotColor)
									.fill(dotFill)
									.mode(StatefulMode::BoxThree)
									.maximumValue(healthMax())
									.rowMainAlign(Alignment::Center)
									.spacer(true)
							)
					)
					
					.child(
						rect()
							.vertical()
							.spacing(5.0)
							.width(Size::Fill)
							
							.child(
								label()
									.text(t!("vtr2e_bloodPotency"))
									.text_align(TextAlign::Center)
									.width(Size::Fill)
							)
							
							.child(
								StatefulTrack::new(bloodPotency)
									.buttonsPerRow(buttonsPerRow)
									.color(dotColor)
									.fill(dotFill)
									.mode(StatefulMode::CircleOne)
									.maximumValue(fixedMax)
									.rowMainAlign(Alignment::Center)
							)
					)
			)
			
			.child(
				rect()
					.cross_align(Alignment::Center)
					.spacing(10.0)
					.vertical()
					.width(Size::percent(34.0))
					
					.child(
						label()
							.text(t!("vtr2e_vitae"))
							.text_align(TextAlign::Center)
							.width(Size::Fill)
					)
					
					.child(
						StatefulTrack::new(vitae)
							.buttonsPerRow(15u64)
							.color(dotColor)
							.fill(dotFill)
							.mode(StatefulMode::CircleOne)
							.maximumValue(vitaeMax())
							.rowMainAlign(Alignment::Center)
							.spacer(true)
					)
			)
			
			.child(
				rect()
					.main_align(Alignment::SpaceBetween)
					.spacing(10.0)
					.vertical()
					.width(Size::percent(33.0))
					
					.child(
						rect()
							.vertical()
							.spacing(5.0)
							.width(Size::Fill)
							
							.child(
								label()
									.text(t!("vtr2e_willpower"))
									.text_align(TextAlign::Center)
									.width(Size::Fill)
							)
							
							.child(
								StatefulTrack::new(willpower)
									.buttonsPerRow(buttonsPerRow)
									.color(dotColor)
									.fill(dotFill)
									.mode(StatefulMode::BoxOne)
									.maximumValue(willpowerMax())
									.rowMainAlign(Alignment::Center)
									.spacer(true)
							)
					)
					
					.child(
						rect()
							.vertical()
							.spacing(5.0)
							.width(Size::Fill)
							
							.child(
								label()
									.text(t!("vtr2e_humanity"))
									.text_align(TextAlign::Center)
									.width(Size::Fill)
							)
							
							.child(
								StatefulTrack::new(humanity)
									.buttonsPerRow(buttonsPerRow)
									.color(dotColor)
									.fill(dotFill)
									.mode(StatefulMode::CircleOne)
									.maximumValue(fixedMax)
									.rowMainAlign(Alignment::Center)
							)
					)
			);
	}
}

impl TrackersElement
{
	pub fn new() -> Self
	{
		return Self
		{
			theme: None,
		};
	}
}
