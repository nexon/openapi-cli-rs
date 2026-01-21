// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "openapi-rs-cli")]
#[command(author = "alberto.lagos")]
#[command(version = "1.0.0")]
#[command(about = "Generate code from OpenAPI specifications", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Generate code from OpenAPI spec
    Generate(GenerateArgs),
}

#[derive(Parser, Debug)]
pub struct GenerateArgs {
    /// Input OpenAPI spec file or directory
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output directory for generated code
    #[arg(short, long)]
    pub output: PathBuf,

    /// Target language (swift, java, etc.)
    #[arg(short, long, default_value = "swift")]
    pub language: String,

    /// Namespace/extension wrapper (e.g., MMIOpenAPIClient)
    #[arg(short, long)]
    pub namespace: Option<String>,

    /// File name prefix (e.g., "MMIOpenAPIClient+")
    #[arg(short = 'p', long)]
    pub file_prefix: Option<String>,

    /// Protocols to implement (comma-separated, e.g., "Codable,Hashable")
    #[arg(long, default_value = "Codable,Hashable")]
    pub protocols: String,

    /// Generate all models in a single file
    #[arg(long, default_value = "false")]
    pub single_file: bool,

    /// Custom templates directory
    #[arg(short, long)]
    pub templates: Option<PathBuf>,
}
