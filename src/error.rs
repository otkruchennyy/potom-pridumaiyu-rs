use thiserror::Error;

#[derive(Debug)]
pub enum DocumentError {
    IdNotFound(u32),
}
