mod components;
mod state;

use std::fs::{read_dir, remove_file};
use std::path::{Path, PathBuf};

use anyhow::Result;
use data::constants::{AppTitle, BackgroundColor, DefaultWindowSize,
	LogMaxDaysKeep, LogPath, LogPrefix, MinimumWindowSize};
use data::io::getDataDir;
use freya::prelude::{LaunchConfig, WindowConfig, launch};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{ToSpan, ZonedDateTime};
use tracing::Level;
use tracing_appender::non_blocking::WorkerGuard;

use crate::components::OcsmApp;

fn main()
{
	let _guard = configureLogger();
	
	launch(LaunchConfig::new()
		.with_window(
			WindowConfig::new_app(OcsmApp)
				.with_background(BackgroundColor)
				.with_min_size(MinimumWindowSize.0, MinimumWindowSize.1)
				.with_size(DefaultWindowSize.0, DefaultWindowSize.1)
				.with_title(AppTitle)
				.with_transparency(false)
		)
	);
}

fn configureLogger() -> WorkerGuard
{
	let dir = getDataDir(true).unwrap();
	
	let logPath = Path::new(&dir)
		.join(LogPath);
	
	if let Err(e) = cleanLogs(logPath.clone())
	{
		println!("Failed to clean up old logs: {:?}", e);
	}
	
	let fileAppender = tracing_appender::rolling::daily(logPath, LogPrefix);
	let (nonBlocking, workerGuard) = tracing_appender::non_blocking(fileAppender);
	
	let format = tracing_subscriber::fmt::format()
		.with_ansi(false)
		.compact();
	
	tracing_subscriber::fmt()
		.event_format(format)
		.with_max_level(Level::INFO)
		.with_writer(nonBlocking)
		.init();
	
	return workerGuard;
}

fn cleanLogs(logPath: impl Into<PathBuf>) -> Result<()>
{
	let cleanDate = ZonedDateTime::now().with_time_zone(TimeZone::UTC) - LogMaxDaysKeep.days();
	
	let empty = Default::default();
	for entry in read_dir(logPath.into())?
	{
		let path = entry?.path();
		if path.is_file()
		{
			if let Some(name) = path.file_name()
			{
				if let Some(nameStr) = name.to_str()
				{
					let dateString = nameStr.replace(&format!("{}.", LogPrefix), empty);
					let logDate = Date::strptime("%F", dateString)?
						.to_zoned_datetime(TimeZone::UTC)?
						.timestamp();
					
					if cleanDate.timestamp().until(logDate)?.is_negative()
					{
						remove_file(path)?;
					}
				}
			}
		}
	}
	
	return Ok(());
}
