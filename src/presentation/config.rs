// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use super::GenerateArgs;
use std::path::PathBuf;

/// Configuration derived from CLI arguments
#[derive(Debug, Clone)]
pub struct Config {
    pub input: PathBuf,
    pub output: PathBuf,
    pub language: String,
    pub namespace: Option<String>,
    pub file_prefix: Option<String>,
    pub protocols: Vec<String>,
    pub single_file: bool,
    pub templates_path: Option<PathBuf>,
}

impl From<GenerateArgs> for Config {
    fn from(args: GenerateArgs) -> Self {
        let protocols = args
            .protocols
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            input: args.input,
            output: args.output,
            language: args.language,
            namespace: args.namespace,
            file_prefix: args.file_prefix,
            protocols,
            single_file: args.single_file,
            templates_path: args.templates,
        }
    }
}
