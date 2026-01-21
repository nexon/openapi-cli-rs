// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use super::Property;
use serde::Serialize;

/// The kind of schema (struct, enum, etc.)
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum SchemaKind {
    /// A struct/class with properties
    Object,
    /// An enum with string cases
    StringEnum,
    /// An enum with integer cases
    IntEnum,
    /// A type alias
    Alias,
}

/// Represents an OpenAPI schema that will be converted to code.
#[derive(Debug, Clone, Serialize)]
pub struct Schema {
    /// The name of the schema (PascalCase)
    pub name: String,
    /// The original name from the OpenAPI spec
    pub original_name: String,
    /// The kind of schema
    pub kind: SchemaKind,
    /// Properties (for Object) or cases (for Enum)
    pub properties: Vec<Property>,
    /// Description from the OpenAPI spec
    pub description: Option<String>,
    /// For enums: the list of possible values
    pub enum_values: Vec<String>,
    /// Protocols/interfaces this schema should implement
    pub protocols: Vec<String>,
}

impl Schema {
    pub fn new_object(name: String, original_name: String) -> Self {
        Self {
            name,
            original_name,
            kind: SchemaKind::Object,
            properties: Vec::new(),
            description: None,
            enum_values: Vec::new(),
            protocols: vec!["Codable".to_string(), "Hashable".to_string()],
        }
    }

    pub fn new_string_enum(name: String, original_name: String, values: Vec<String>) -> Self {
        Self {
            name,
            original_name,
            kind: SchemaKind::StringEnum,
            properties: Vec::new(),
            description: None,
            enum_values: values,
            protocols: vec![
                "String".to_string(),
                "Codable".to_string(),
                "CaseIterable".to_string(),
            ],
        }
    }

    pub fn with_properties(mut self, properties: Vec<Property>) -> Self {
        self.properties = properties;
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_protocols(mut self, protocols: Vec<String>) -> Self {
        self.protocols = protocols;
        self
    }

    pub fn is_enum(&self) -> bool {
        matches!(self.kind, SchemaKind::StringEnum | SchemaKind::IntEnum)
    }
}
