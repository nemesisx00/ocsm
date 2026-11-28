use freya::prelude::{Color, CornerRadius};

pub const AppDirName: &str = "ocsm";
pub const AppTitle: &str = "Open Character Sheet Manager";
pub const DefaultWindowSize: (f64, f64) = (1280.0, 720.0);
pub const MinimumWindowSize: (f64, f64) = (880.0, 495.0);
pub const LogPath: &str = "logs";
pub const LogPrefix: &str = "app.log";
pub const LogMaxDaysKeep: i64 = 32;

pub const DateTimeFormat_24: &str = "%Y-%m-%d %H:%M";
pub const DateTimeFormat_12: &str = "%Y-%m-%d %I:%M %p";

pub const CornerRadius: CornerRadius = CornerRadius::new_all(5.0);
pub const SheetListNodeHeight: f32 = 75.0;

pub const BackgroundColor: Color = Color::from_rgb(35, 35, 35);
pub const ButtonBackgroundColor: Color = Color::from_rgb(26, 26, 26);
pub const ButtonHoverColor: Color = Color::from_rgb(48, 48, 48);
pub const BorderColor: Color = Color::from_rgb(78, 78, 78);
pub const StatefulColorGrey: Color = Color::from_rgb(169, 171, 176);
pub const StatefulColorRed: Color = Color::from_rgb(85, 0, 0);
pub const TextColor: Color = Color::from_rgb(204, 204, 204);
