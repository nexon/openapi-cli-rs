// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TemplateEngineError {
    #[error("Template not found: {0}")]
    TemplateNotFound(String),
    #[error("Failed to parse template: {0}")]
    ParseError(String),
    #[error("Failed to render template: {0}")]
    RenderError(String),
}

/// Trait for rendering templates with data.
pub trait TemplateEngine {
    /// Renders a template with the given context data.
    fn render(
        &self,
        template_name: &str,
        context: &HashMap<String, serde_json::Value>,
    ) -> Result<String, TemplateEngineError>;

    /// Loads templates for a specific language.
    fn load_language_templates(&mut self, language: &str) -> Result<(), TemplateEngineError>;
}
