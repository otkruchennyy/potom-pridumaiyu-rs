// use thiserror::Error;
use std::path::PathBuf;
use tracing_appender::rolling::InitError;

#[derive(Debug)]
pub enum DocumentError {
    IdNotFound(u32),
    IdOutOfRange(u32)
}

#[derive(Debug)]
pub enum LogError {
    CreateDir(std::io::Error),
    OpenFile(InitError),
    AlreadyInitialized,
}

#[derive(Debug)]
pub enum ConfigError {
    FailedToRead(PathBuf),
    ThemeUnsuitableHexValue(String),
    CannotDeserialize,
    CannotSeparateChannel(String),
}
