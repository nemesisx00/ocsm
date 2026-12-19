use data::constants::{StatefulColorGrey, StatefulColorRed};
use data::stateful::{StateValue, StatefulMode, StatefulValue};
use freya::components::SvgViewer;
use freya::elements::extensions::{ContainerPositionExt, EffectExt};
use freya::icons::{self, lucide};
use freya::prelude::{ChildrenExt, Color, Component, ContainerSizeExt,
	ContainerWithContentExt, EventHandler, EventHandlersExt, IntoElement,
	Position, Size, rect};
use freya::winit::window::CursorIcon;

#[derive(Clone, PartialEq)]
pub struct StatefulButton
{
	active: bool,
	color: Option<Color>,
	fill: Option<Color>,
	height: Size,
	index: u64,
	innerHeight: Size,
	innerWidth: Size,
	mode: StatefulMode,
	value: StatefulValue,
	pressHandler: EventHandler<u64>,
	width: Size,
}

impl Component for StatefulButton
{
	fn render(&self) -> impl IntoElement
	{
		let active = self.active;
		let index = self.index;
		let mode = self.mode;
		let stateValue = self.value.value(mode, index);
		
		let isSquare = self.mode == StatefulMode::BoxOne
				|| self.mode == StatefulMode::BoxTwo
				|| self.mode == StatefulMode::BoxThree;
		
		let showEmptyCircle = (
				self.mode == StatefulMode::CircleOne
				|| self.mode == StatefulMode::CircleThree
			) && stateValue.is_none();
		
		let empty = match self.mode
		{
			StatefulMode::BoxOne
			| StatefulMode::BoxTwo
			| StatefulMode::BoxThree
				=> lucide::square(),
			
			_ => lucide::circle(),
		};
		
		let fill = match stateValue
		{
			None => None,
			Some(state) => Some(generateBaseIcon(
				state,
				self.innerHeight.clone(),
				self.innerWidth.clone(),
				self.color,
				self.fill,
			)),
		};
		
		let handler = self.pressHandler.clone();
		let pressHandler = match active
		{
			true => EventHandler::new(move |_| handler.call(index)),
			false => EventHandler::new(move |_| {}),
		};
		
		return rect()
			.center()
			.height(self.height.clone())
			.on_press(pressHandler)
			.width(self.width.clone())
			
			.maybe_child((isSquare || showEmptyCircle).then(||
				SvgViewer::new(empty)
					.color(match self.color
					{
						None => StatefulColorGrey,
						Some(color) => color,
					})
					.cursor(CursorIcon::Pointer)
					.height(self.innerHeight.clone())
					.width(self.innerWidth.clone())
			))
			
			.maybe_child(stateValue.is_some_and(|s| s == StateValue::BoxThree)
				.then(||
					generateBaseIcon(
						StateValue::BoxTwo,
						self.innerHeight.clone(),
						self.innerWidth.clone(),
						self.color,
						self.fill,
					)
				)
			)
			
			.maybe_child(fill);
	}
}

impl StatefulButton
{
	pub fn new(
		index: impl Into<u64>,
		mode: impl Into<StatefulMode>,
		value: impl Into<StatefulValue>,
		pressHandler: impl Into<EventHandler<u64>>,
	) -> Self
	{
		let size = Size::px(18.0);
		
		return Self
		{
			active: true,
			color: None,
			fill: None,
			height: size.clone(),
			index: index.into(),
			innerHeight: size.clone(),
			innerWidth: size.clone(),
			mode: mode.into(),
			value: value.into(),
			pressHandler: pressHandler.into(),
			width: size.clone(),
		};
	}
	
	pub fn active(mut self, value: impl Into<bool>) -> Self
	{
		self.active = value.into();
		return self;
	}
	
	pub fn color(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.color = value.into();
		return self;
	}
	
	pub fn fill(mut self, value: impl Into<Option<Color>>) -> Self
	{
		self.fill = value.into();
		return self;
	}
	
	pub fn height(mut self, size: impl Into<Size>) -> Self
	{
		self.height = size.into();
		return self;
	}
	
	pub fn width(mut self, size: impl Into<Size>) -> Self
	{
		self.width = size.into();
		return self;
	}
}

fn generateBaseIcon(
	state: StateValue,
	height: Size,
	width: Size,
	color: Option<Color>,
	fill: Option<Color>
) -> impl IntoElement
{
	return rect()
		.center()
		.height(height.clone())
		.position(Position::new_absolute())
		.width(width.clone())
		.child(
			match state
			{
				StateValue::BoxOne => SvgViewer::new(icons::lucide::minus())
					.rotation(-45.0),
				
				StateValue::BoxTwo => SvgViewer::new(icons::lucide::x())
					.stroke_width(2.0),
				
				StateValue::BoxThree => SvgViewer::new(icons::lucide::minus())
					.rotation(90.0)
					.stroke_width(2.0),
				
				StateValue::CircleOne
				| StateValue::CircleHalf => SvgViewer::new(icons::lucide::circle()),
				
				StateValue::CircleRed => SvgViewer::new(icons::lucide::circle())
					.fill(StatefulColorRed),
			}
				.color(match color
				{
					None => StatefulColorGrey,
					Some(color) => color,
				})
				.cursor(CursorIcon::Pointer)
				.fill(match fill
				{
					None => StatefulColorGrey,
					Some(color) => color,
				})
				.height(height)
				.width(width)
		);
}
