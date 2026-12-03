use serde::{Deserialize, Serialize};
use strum_macros::{AsRefStr, EnumIter, EnumString};

#[derive(AsRefStr, Clone, Copy, Debug, Default, Deserialize, EnumIter, EnumString, Eq, Hash, PartialEq, PartialOrd, Ord, Serialize)]
pub enum DisciplineNames
{
	Animalism,
	Auspex,
	Celerity,
	Dominate,
	Majesty,
	Nightmare,
	Obfuscate,
	Protean,
	Resilience,
	Vigor,
	
	// Including the covenant blood sorceries here, since they function like Disciplines
	#[strum(to_string = "Coils of the Dragon")]
	CoilsOfTheDragon,
	
	#[serde(alias = "Cruac")]
	Crúac,
	
	#[strum(to_string = "Theban Sorcery")]
	ThebanSorcery,
	
	#[default]
	None,
}
