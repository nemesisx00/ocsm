use freya::components::{MenuItem, ScrollView, Select, SelectThemePartialExt};
use freya::elements::extensions::{ChildrenExt, ContainerSizeExt};
use freya::prelude::{Component, IntoElement, WritableUtils, use_side_effect,
	use_state};
use freya::radio::Writable;
use freya::torin::size::Size;

#[derive(Clone, PartialEq)]
pub struct GenericSelect<T: Clone + Default + PartialEq + ToString + 'static>
{
	list: Vec<T>,
	selected: Writable<Option<T>>,
	width: Size,
}

impl<T: Clone + Default + PartialEq + ToString + 'static> Component for GenericSelect<T>
{
	fn render(&self) -> impl IntoElement
	{
		let mut selected = use_state(|| 0);
		
		use_side_effect({
			let list = self.list.clone();
			let mut selectedMerit = self.selected.clone();
			move || selectedMerit.set_if_modified(list.get(selected()).cloned())
		});
		
		return Select::new()
			.selected_item(
				self.list.get(selected())
				.cloned()
				.unwrap_or_default()
				.to_string()
			)
			.width(self.width.clone())
			
			.child(
				ScrollView::new()
					.height(Size::px(175.0))
					.width(Size::px(150.0))
					
					.children(self.list.iter().cloned().enumerate().map(|(i, item)| {
						MenuItem::new()
							.selected(selected() == i)
							.on_press(move |_| selected.set_if_modified(i))
							
							.child(item.to_string())
					}))
			);
	}
}

impl<T: Clone + Default + PartialEq + ToString + 'static> GenericSelect<T>
{
	pub fn new(
		list: impl Into<Vec<T>>,
		selected: impl Into<Writable<Option<T>>>
	) -> Self
	{
		return Self
		{
			list: list.into(),
			selected: selected.into(),
			width: Default::default(),
		};
	}
	
	pub fn width(mut self, size: impl Into<Size>) -> Self
	{
		self.width = size.into();
		return self;
	}
}
