// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use std::path::Path;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CodeWriterError {
    #[error("Failed to create directory: {0}")]
    DirectoryCreationError(String),
    #[error("Failed to write file: {0}")]
    FileWriteError(String),
}

/// Trait for writing generated code to files.
pub trait CodeWriter {
    /// Writes content to a file at the given path.
    fn write_file(&self, path: &Path, content: &str) -> Result<(), CodeWriterError>;

    /// Ensures the output directory exists.
    fn ensure_directory(&self, path: &Path) -> Result<(), CodeWriterError>;
}
