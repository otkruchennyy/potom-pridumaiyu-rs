use serde::{Deserialize, Deserializer};
use std::collections::HashMap;
use crate::error::ConfigError;
use tracing::{debug, info, warn, error};

#[derive(Deserialize, Debug)]
pub struct ColorRGB {
    pub hex: String,
}

impl ColorRGB {
    pub fn parse(&self) -> Result<[u8; 3], ConfigError> {
        let hex = self.hex.trim_start_matches('#').to_uppercase();
        if hex.len() != 6 {
            error!("Lenght of youre hex code '{}' in youre theme unsuitable, fix youre theme file and reimport it again. theme match to ", hex);
            return Err(ConfigError::ThemeUnsuitableHexValue(hex));
        }
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            error!("Youre hex code '{}' in youre theme unsuitable, fix youre theme file and reimport it again. theme match to ", hex);
            return Err(ConfigError::ThemeUnsuitableHexValue(hex));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Red' after all checks")))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Green' after all checks")))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Blue' after all checks")))?;
        Ok([r, g, b])
    }
}

#[derive(Deserialize, Debug)]
pub struct ColorRGBA {
    hex: String,
}

impl ColorRGBA {
    pub fn parse(&self) -> Result<[u8; 4], ConfigError> {
        let hex = self.hex.trim_start_matches('#').to_uppercase();
        if hex.len() != 6 {
            error!("Lenght of youre hex code '{}' in youre theme unsuitable, fix youre theme file and reimport it again. theme match to ", hex);
            return Err(ConfigError::ThemeUnsuitableHexValue(hex));
        }
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            error!("Youre hex code '{}' in youre theme unsuitable, fix youre theme file and reimport it again. theme match to ", hex);
            return Err(ConfigError::ThemeUnsuitableHexValue(hex));
        }
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Red' after all checks")))?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Green' after all checks")))?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Blue' after all checks")))?;
        let a = u8::from_str_radix(&hex[6..8], 16)
            .map_err(|_| ConfigError::CannotSeparateChannel(String::from("Failed to separate channel 'Alpha' after all checks")))?;
        Ok([r, g, b, a])
    }
}

#[derive(Debug)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub rotation: f32, // градусы
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotation: 0.0,
        }
    }
}

#[derive(Debug)]
pub struct IdCounter {
    pub next_id: u32,
}

impl IdCounter {
    pub fn new() -> Self {
        IdCounter { next_id: 0 }
    }
    pub fn next(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }
}

#[derive(Deserialize, Debug)]
struct Theme {
    marker: HashMap<String, [u8; 3]>,
}
