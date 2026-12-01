use cofd::data::CofdSheet;
use data::game::GameSystem;
use freya::prelude::WritableUtils;
use freya::radio::Radio;
use vtr2e::data::Vtr2eSheet;

#[derive(Clone)]
pub struct SheetData
{
	// Chronicles of Darkness
	pub cofd: Radio<CofdSheet, GameSystem>,
	pub vtr2e: Radio<Vtr2eSheet, GameSystem>,
}

impl SheetData
{
	pub fn clearAll(&mut self)
	{
		self.cofd.set_if_modified(Default::default());
		self.vtr2e.set_if_modified(Default::default());
	}
}
