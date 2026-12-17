pub mod setting;
pub mod theme;


use std::path::Path;
use crate::error::ConfigError;
use serde::Deserialize;
pub fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, ConfigError> {
    Deserialize()
}
