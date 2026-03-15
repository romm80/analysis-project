use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Parse error: {0}")]
    Parse(#[from] ParseIntError),
    
    #[error("Validation error: {0}")]
    Validation(String),
}