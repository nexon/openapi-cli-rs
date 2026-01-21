// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use super::Config;
use crate::data::{FileWriter, MustacheEngine, OpenApiParser};
use crate::domain::entities::Schema;
use crate::domain::ports::{CodeWriter, SpecInfo, SpecReader, TemplateEngine};
use serde_json::{json, Value};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GeneratorError {
    #[error("Failed to read spec: {0}")]
    SpecReadError(String),
    #[error("Failed to load templates: {0}")]
    TemplateError(String),
    #[error("Failed to write output: {0}")]
    WriteError(String),
    #[error("Input path does not exist: {0}")]
    InputNotFound(String),
}

pub struct Generator {
    config: Config,
    parser: OpenApiParser,
    writer: FileWriter,
    template_engine: MustacheEngine,
}

impl Generator {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            parser: OpenApiParser::new(),
            writer: FileWriter::new(),
            template_engine: MustacheEngine::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), GeneratorError> {
        // Validate input exists
        if !self.config.input.exists() {
            return Err(GeneratorError::InputNotFound(
                self.config.input.display().to_string(),
            ));
        }

        // Load templates
        if let Some(templates_path) = &self.config.templates_path {
            self.template_engine
                .load_from_path(templates_path, &self.config.language)
                .map_err(|e| GeneratorError::TemplateError(e.to_string()))?;
        } else {
            self.template_engine
                .load_language_templates(&self.config.language)
                .map_err(|e| GeneratorError::TemplateError(e.to_string()))?;
        }

        // Read schemas
        let spec_result = if self.config.input.is_dir() {
            self.parser
                .read_specs_from_dir(&self.config.input)
                .map_err(|e| GeneratorError::SpecReadError(e.to_string()))?
        } else {
            self.parser
                .read_spec(&self.config.input)
                .map_err(|e| GeneratorError::SpecReadError(e.to_string()))?
        };

        let schemas = spec_result.schemas;
        let spec_info = spec_result.info;

        println!("Found {} schemas to generate", schemas.len());
        println!("  From: {} v{}", spec_info.title, spec_info.version);

        // Ensure output directory exists
        self.writer
            .ensure_directory(&self.config.output)
            .map_err(|e| GeneratorError::WriteError(e.to_string()))?;

        // Generate code
        if self.config.single_file {
            self.generate_single_file(&schemas, &spec_info)?;
        } else {
            self.generate_multiple_files(&schemas, &spec_info)?;
        }

        println!("Code generation complete!");
        Ok(())
    }

    fn generate_single_file(&self, schemas: &[Schema], spec_info: &SpecInfo) -> Result<(), GeneratorError> {
        let mut all_content = String::new();

        // Add header once
        let header_context = self.build_header_context("Models", spec_info);
        if let Ok(header) = self.template_engine.render("header", &header_context) {
            all_content.push_str(&header);
            all_content.push_str("\n\n");
        }

        // Add namespace opening if configured
        if let Some(ns) = &self.config.namespace {
            all_content.push_str(&format!("public extension {} {{\n\n", ns));
        }

        for schema in schemas {
            let context = self.build_schema_context(schema, false, spec_info);
            let template_name = if schema.is_enum() { "enum" } else { "model" };

            match self.template_engine.render(template_name, &context) {
                Ok(code) => {
                    all_content.push_str(&code);
                    all_content.push_str("\n\n");
                }
                Err(e) => {
                    eprintln!("Warning: Failed to generate {}: {}", schema.name, e);
                }
            }
        }

        // Add namespace closing if configured
        if self.config.namespace.is_some() {
            all_content.push_str("}\n");
        }

        let file_name = format!(
            "{}Models.swift",
            self.config.file_prefix.as_deref().unwrap_or("")
        );
        let output_path = self.config.output.join(&file_name);

        self.writer
            .write_file(&output_path, &all_content)
            .map_err(|e| GeneratorError::WriteError(e.to_string()))?;

        println!("  Generated: {}", file_name);
        Ok(())
    }

    fn generate_multiple_files(&self, schemas: &[Schema], spec_info: &SpecInfo) -> Result<(), GeneratorError> {
        for schema in schemas {
            let context = self.build_schema_context(schema, true, spec_info);
            let template_name = if schema.is_enum() { "enum" } else { "model" };

            match self.template_engine.render(template_name, &context) {
                Ok(code) => {
                    let file_name = format!(
                        "{}{}.swift",
                        self.config.file_prefix.as_deref().unwrap_or(""),
                        schema.name
                    );
                    let output_path = self.config.output.join(&file_name);

                    self.writer
                        .write_file(&output_path, &code)
                        .map_err(|e| GeneratorError::WriteError(e.to_string()))?;

                    println!("  Generated: {}", file_name);
                }
                Err(e) => {
                    eprintln!("Warning: Failed to generate {}: {}", schema.name, e);
                }
            }
        }

        Ok(())
    }

    fn build_header_context(&self, file_name: &str, spec_info: &SpecInfo) -> HashMap<String, Value> {
        let mut context = HashMap::new();
        context.insert("file_name".to_string(), json!(file_name));
        context.insert("spec_title".to_string(), json!(spec_info.title));
        context.insert("spec_version".to_string(), json!(spec_info.version));
        context
    }

    fn build_schema_context(&self, schema: &Schema, include_header: bool, spec_info: &SpecInfo) -> HashMap<String, Value> {
        let mut context = HashMap::new();

        // Basic schema info
        context.insert("class_name".to_string(), json!(schema.name));
        context.insert("original_name".to_string(), json!(schema.original_name));
        context.insert("file_name".to_string(), json!(schema.name));
        
        // Spec info
        context.insert("spec_title".to_string(), json!(spec_info.title));
        context.insert("spec_version".to_string(), json!(spec_info.version));

        if let Some(desc) = &schema.description {
            context.insert("description".to_string(), json!(desc));
            context.insert("has_description".to_string(), json!(true));
        }

        // Namespace
        if let Some(ns) = &self.config.namespace {
            context.insert("namespace".to_string(), json!(ns));
            context.insert("has_namespace".to_string(), json!(true));
        }

        // Include header for multi-file mode
        context.insert("include_header".to_string(), json!(include_header));

        // Protocols
        context.insert("protocols".to_string(), json!(self.config.protocols));
        context.insert(
            "protocols_string".to_string(),
            json!(self.config.protocols.join(", ")),
        );

        // Properties
        let properties: Vec<Value> = schema
            .properties
            .iter()
            .enumerate()
            .map(|(i, prop)| {
                let is_last = i == schema.properties.len() - 1;
                json!({
                    "name": prop.name,
                    "original_name": if prop.needs_coding_key() { Some(&prop.original_name) } else { None },
                    "type": prop.swift_type(),
                    "is_optional": prop.is_optional,
                    "description": prop.description,
                    "has_description": prop.description.is_some(),
                    "needs_coding_key": prop.needs_coding_key(),
                    "is_last": is_last,
                })
            })
            .collect();

        context.insert("properties".to_string(), json!(properties));
        context.insert("has_properties".to_string(), json!(!schema.properties.is_empty()));

        // Enum values
        if schema.is_enum() {
            let enum_values: Vec<Value> = schema
                .enum_values
                .iter()
                .enumerate()
                .map(|(i, val)| {
                    let is_last = i == schema.enum_values.len() - 1;
                    json!({
                        "value": val,
                        "case_name": to_swift_enum_case(val),
                        "is_last": is_last,
                    })
                })
                .collect();
            context.insert("enum_values".to_string(), json!(enum_values));
            context.insert("is_enum".to_string(), json!(true));
        }

        context
    }
}

/// Converts a string value to a valid Swift enum case name
fn to_swift_enum_case(value: &str) -> String {
    use convert_case::{Case, Casing};
    
    let case_name = value.to_case(Case::Camel);
    
    // Handle reserved keywords
    let reserved = ["default", "case", "class", "struct", "enum", "self", "Self"];
    if reserved.contains(&case_name.as_str()) {
        format!("`{}`", case_name)
    } else if case_name.chars().next().map(|c| c.is_numeric()).unwrap_or(false) {
        format!("_{}", case_name)
    } else {
        case_name
    }
}
