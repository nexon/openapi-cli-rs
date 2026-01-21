// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use crate::domain::ports::{TemplateEngine, TemplateEngineError};
use mustache::Template;
use rust_embed::Embed;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

#[derive(Embed)]
#[folder = "templates/"]
pub struct TemplateAssets;

pub struct MustacheEngine {
    templates: HashMap<String, Template>,
    language: String,
}

impl MustacheEngine {
    pub fn new() -> Self {
        Self {
            templates: HashMap::new(),
            language: String::new(),
        }
    }

    /// Loads templates from a custom directory path
    pub fn load_from_path(&mut self, templates_path: &Path, language: &str) -> Result<(), TemplateEngineError> {
        self.language = language.to_string();
        self.templates.clear();

        let lang_path = templates_path.join(language);
        if !lang_path.exists() {
            return Err(TemplateEngineError::TemplateNotFound(format!(
                "Language directory not found: {}",
                lang_path.display()
            )));
        }

        for entry in std::fs::read_dir(&lang_path).map_err(|e| {
            TemplateEngineError::TemplateNotFound(format!("Failed to read templates: {}", e))
        })? {
            let entry = entry.map_err(|e| {
                TemplateEngineError::TemplateNotFound(format!("Failed to read entry: {}", e))
            })?;
            let path = entry.path();
            
            if path.extension().and_then(|s| s.to_str()) == Some("mustache") {
                let name = path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_string();
                
                let content = std::fs::read_to_string(&path).map_err(|e| {
                    TemplateEngineError::ParseError(format!("Failed to read {}: {}", path.display(), e))
                })?;
                
                let template = mustache::compile_str(&content).map_err(|e| {
                    TemplateEngineError::ParseError(format!("Failed to compile {}: {}", name, e))
                })?;
                
                self.templates.insert(name, template);
            }
        }

        Ok(())
    }
}

impl Default for MustacheEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateEngine for MustacheEngine {
    fn render(
        &self,
        template_name: &str,
        context: &HashMap<String, Value>,
    ) -> Result<String, TemplateEngineError> {
        let template = self.templates.get(template_name).ok_or_else(|| {
            TemplateEngineError::TemplateNotFound(format!(
                "Template '{}' not found for language '{}'",
                template_name, self.language
            ))
        })?;

        // Render using serde_json Value directly
        template
            .render_to_string(context)
            .map_err(|e| TemplateEngineError::RenderError(e.to_string()))
    }

    fn load_language_templates(&mut self, language: &str) -> Result<(), TemplateEngineError> {
        self.language = language.to_string();
        self.templates.clear();

        let prefix = format!("{}/", language);
        
        for file_path in TemplateAssets::iter() {
            if file_path.starts_with(&prefix) && file_path.ends_with(".mustache") {
                let name = file_path
                    .strip_prefix(&prefix)
                    .unwrap_or(&file_path)
                    .strip_suffix(".mustache")
                    .unwrap_or(&file_path)
                    .to_string();

                if let Some(content) = TemplateAssets::get(&file_path) {
                    let content_str = std::str::from_utf8(content.data.as_ref())
                        .map_err(|e| TemplateEngineError::ParseError(e.to_string()))?;

                    let template = mustache::compile_str(content_str)
                        .map_err(|e| TemplateEngineError::ParseError(e.to_string()))?;

                    self.templates.insert(name, template);
                }
            }
        }

        if self.templates.is_empty() {
            return Err(TemplateEngineError::TemplateNotFound(format!(
                "No templates found for language: {}",
                language
            )));
        }

        Ok(())
    }
}
