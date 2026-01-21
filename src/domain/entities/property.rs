// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use super::TypeMapping;
use serde::Serialize;

/// Represents a property of a schema (struct field or enum case).
#[derive(Debug, Clone, Serialize)]
pub struct Property {
    /// The property name in the target language (camelCase for Swift)
    pub name: String,
    /// The original property name from the OpenAPI spec
    pub original_name: String,
    /// The type of this property
    pub type_mapping: TypeMapping,
    /// Whether this property is optional/nullable
    pub is_optional: bool,
    /// Description from the OpenAPI spec
    pub description: Option<String>,
    /// Default value if any
    pub default_value: Option<String>,
}

impl Property {
    pub fn new(name: String, original_name: String, type_mapping: TypeMapping) -> Self {
        Self {
            name,
            original_name,
            type_mapping,
            is_optional: false,
            description: None,
            default_value: None,
        }
    }

    pub fn optional(mut self) -> Self {
        self.is_optional = true;
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// Returns the Swift type string for this property
    pub fn swift_type(&self) -> String {
        let base = self.type_mapping.to_swift_type();
        if self.is_optional && !self.type_mapping.is_optional {
            format!("{}?", base)
        } else {
            base
        }
    }

    /// Whether CodingKeys needs a custom raw value (original_name differs from name)
    pub fn needs_coding_key(&self) -> bool {
        self.name != self.original_name
    }
}
