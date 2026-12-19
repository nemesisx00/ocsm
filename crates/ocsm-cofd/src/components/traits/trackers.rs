use components::stateful::StatefulTrack;
use data::game::GameSystem;
use data::stateful::{StatefulMode, StatefulValue};
use freya::components::get_theme;
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt,
	ContainerWithContentExt};
use freya::elements::rect::rect;
use freya::i18n::t;
use freya::prelude::{Component, IntoElement, WritableUtils, use_side_effect,
	use_state};
use freya::radio::use_radio;
use freya::torin::alignment::Alignment;
use freya::torin::size::Size;

use crate::components::{CofdSheetElementTheme, CofdSheetElementThemePartial,
	CofdSheetElementThemePreference};
use crate::data::CofdSheet;

#[derive(Clone, PartialEq)]
pub struct CofdTrackersElement
{
	theme: Option<CofdSheetElementThemePartial>,
}

impl Component for CofdTrackersElement
{
	fn render(&self) -> impl IntoElement
	{
		let mut sheet = use_radio::<CofdSheet, GameSystem>(GameSystem::Cofd);
		
		let health = use_state(|| sheet.read().health);
		let mut healthMax = use_state(|| sheet.read().calculateMaxHealth());
		let integrity = use_state(|| StatefulValue::from(sheet.read().integrity));
		let willpower = use_state(|| StatefulValue::from(sheet.read().willpower));
		let mut willpowerMax = use_state(|| sheet.read().calculateMaxWillpower());
		
		let buttonsPerRow = 10u64;
		let integrityMax = 10u64;
		
		let CofdSheetElementTheme
		{
			accent: _accent,
            background: _background,
            color: _color,
            dotColor,
            dotFill,
        } = get_theme!(&self.theme, CofdSheetElementThemePreference, "cofd_sheet_element");
		
		use_side_effect(move || healthMax.set_if_modified(sheet.read().calculateMaxHealth()));
		use_side_effect(move || willpowerMax.set_if_modified(sheet.read().calculateMaxWillpower()));
		
		use_side_effect(move || {
			sheet.write().health = health();
			sheet.write().integrity = integrity().one;
			sheet.write().willpower = willpower().one;
		});
		
		return rect()
			.horizontal()
			.main_align(Alignment::Center)
			.width(Size::flex(1.0))
			
			.child(
				rect()
					.cross_align(Alignment::Center)
					.spacing(5.0)
					.vertical()
					.width(Size::percent(33.0))
					
					.child(t!("cofd_health"))
					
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
					.cross_align(Alignment::Center)
					.spacing(10.0)
					.vertical()
					.width(Size::percent(34.0))
					
					.child(t!("cofd_willpower"))
					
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
					.cross_align(Alignment::Center)
					.spacing(10.0)
					.vertical()
					.width(Size::percent(33.0))
					
					.child(t!("cofd_integrity"))
					
					.child(
						StatefulTrack::new(integrity)
							.buttonsPerRow(buttonsPerRow)
							.color(dotColor)
							.fill(dotFill)
							.mode(StatefulMode::CircleOne)
							.maximumValue(integrityMax)
							.rowMainAlign(Alignment::Center)
					)
			);
	}
}

impl CofdTrackersElement
{
	pub fn new() -> Self
	{
		return Self
		{
			theme: None,
		};
	}
}
