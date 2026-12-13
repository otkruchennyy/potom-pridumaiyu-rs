use std::panic;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use crate::error::LogError;

pub fn init() -> Result<WorkerGuard, LogError> {
    std::fs::create_dir_all("logs").map_err(LogError::CreateDir)?;

    let appender = RollingFileAppender::builder()
        .rotation(Rotation::NEVER)
        .filename_prefix("app.log")
        .build("logs")
        .map_err(LogError::OpenFile)?;

    let (writer, guard) = tracing_appender::non_blocking(appender);

    tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .try_init()
        .map_err(|_| LogError::AlreadyInitialized)?;

    panic::set_hook(Box::new(|info| {
        tracing::error!("panic: {info}");
    }));

    Ok(guard)
}
