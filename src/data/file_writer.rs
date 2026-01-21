// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use crate::domain::ports::{CodeWriter, CodeWriterError};
use std::fs;
use std::path::Path;

pub struct FileWriter;

impl FileWriter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for FileWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl CodeWriter for FileWriter {
    fn write_file(&self, path: &Path, content: &str) -> Result<(), CodeWriterError> {
        fs::write(path, content).map_err(|e| {
            CodeWriterError::FileWriteError(format!("{}: {}", path.display(), e))
        })
    }

    fn ensure_directory(&self, path: &Path) -> Result<(), CodeWriterError> {
        fs::create_dir_all(path).map_err(|e| {
            CodeWriterError::DirectoryCreationError(format!("{}: {}", path.display(), e))
        })
    }
}
