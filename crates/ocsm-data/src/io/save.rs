use serde::{Deserialize, Serialize};

use crate::game::GameSystem;
use crate::traits::CharacterSheet;

pub const SaveFileExtension: &str = "ocsf";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SaveFile<T: CharacterSheet>
{
	gameSystem: GameSystem,
	sheet: T,
}
