// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use serde::Serialize;

/// Represents an abstract type mapping, agnostic of target language.
/// The template engine will convert this to the appropriate language type.
#[derive(Debug, Clone, Serialize)]
pub struct TypeMapping {
    /// The base type name (e.g., "String", "Int", "Bool", "CustomType")
    pub base_type: String,
    /// Whether this is an array type
    pub is_array: bool,
    /// Whether this is optional/nullable
    pub is_optional: bool,
    /// For dictionary/map types, the key type
    pub key_type: Option<Box<TypeMapping>>,
    /// For dictionary/map types, the value type
    pub value_type: Option<Box<TypeMapping>>,
    /// Format hint (e.g., "date-time", "uuid", "int64")
    pub format: Option<String>,
}

impl TypeMapping {
    pub fn string() -> Self {
        Self {
            base_type: "String".to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: None,
        }
    }

    pub fn integer() -> Self {
        Self {
            base_type: "Int".to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: None,
        }
    }

    pub fn integer64() -> Self {
        Self {
            base_type: "Int64".to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: Some("int64".to_string()),
        }
    }

    pub fn number() -> Self {
        Self {
            base_type: "Double".to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: None,
        }
    }

    pub fn boolean() -> Self {
        Self {
            base_type: "Bool".to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: None,
        }
    }

    pub fn custom(name: &str) -> Self {
        Self {
            base_type: name.to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: None,
        }
    }

    pub fn array(item_type: TypeMapping) -> Self {
        Self {
            base_type: item_type.base_type.clone(),
            is_array: true,
            is_optional: false,
            key_type: None,
            value_type: Some(Box::new(item_type)),
            format: None,
        }
    }

    pub fn dictionary(key_type: TypeMapping, value_type: TypeMapping) -> Self {
        Self {
            base_type: "Dictionary".to_string(),
            is_array: false,
            is_optional: false,
            key_type: Some(Box::new(key_type)),
            value_type: Some(Box::new(value_type)),
            format: None,
        }
    }

    pub fn optional(mut self) -> Self {
        self.is_optional = true;
        self
    }

    pub fn any() -> Self {
        Self {
            base_type: "AnyCodable".to_string(),
            is_array: false,
            is_optional: false,
            key_type: None,
            value_type: None,
            format: None,
        }
    }

    /// Returns the Swift type string representation
    pub fn to_swift_type(&self) -> String {
        let base = if self.is_array {
            format!("[{}]", self.base_type)
        } else if self.key_type.is_some() && self.value_type.is_some() {
            let key = self.key_type.as_ref().unwrap().to_swift_type();
            let value = self.value_type.as_ref().unwrap().to_swift_type();
            format!("[{}: {}]", key, value)
        } else {
            self.base_type.clone()
        };

        if self.is_optional {
            format!("{}?", base)
        } else {
            base
        }
    }
}
