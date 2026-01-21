// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use crate::domain::entities::Schema;
use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SpecReaderError {
    #[error("Failed to read file: {0}")]
    FileReadError(String),
    #[error("Failed to parse OpenAPI spec: {0}")]
    ParseError(String),
    #[error("Invalid spec format: {0}")]
    InvalidFormat(String),
}

/// Information about the OpenAPI spec
#[derive(Debug, Clone, Default)]
pub struct SpecInfo {
    pub title: String,
    pub version: String,
}

/// Result of reading an OpenAPI spec
#[derive(Debug)]
pub struct SpecResult {
    pub schemas: Vec<Schema>,
    pub info: SpecInfo,
}

/// Trait for reading OpenAPI specifications and converting to domain schemas.
pub trait SpecReader {
    /// Reads an OpenAPI spec from a file and returns the parsed schemas.
    fn read_spec(&self, path: &Path) -> Result<SpecResult, SpecReaderError>;

    /// Reads all OpenAPI specs from a directory.
    fn read_specs_from_dir(&self, dir: &Path) -> Result<SpecResult, SpecReaderError>;
}
