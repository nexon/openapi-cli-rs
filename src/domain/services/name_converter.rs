// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use convert_case::{Case, Casing};

/// Service for converting names between different cases/conventions.
pub struct NameConverter;

impl NameConverter {
    /// Converts a name to PascalCase (for type names)
    pub fn to_pascal_case(name: &str) -> String {
        name.to_case(Case::Pascal)
    }

    /// Converts a name to camelCase (for property names)
    pub fn to_camel_case(name: &str) -> String {
        name.to_case(Case::Camel)
    }

    /// Converts a name to snake_case
    pub fn to_snake_case(name: &str) -> String {
        name.to_case(Case::Snake)
    }

    /// Ensures a name is a valid Swift identifier
    pub fn to_valid_swift_identifier(name: &str) -> String {
        let mut result = name.to_string();

        // Swift reserved keywords that need escaping
        let reserved = [
            "class", "struct", "enum", "protocol", "extension", "func", "var", "let", "if", "else",
            "switch", "case", "default", "for", "while", "repeat", "break", "continue", "return",
            "throw", "try", "catch", "import", "typealias", "associatedtype", "init", "deinit",
            "subscript", "operator", "precedencegroup", "true", "false", "nil", "self", "Self",
            "super", "where", "in", "is", "as", "Any", "Type", "Error", "description", "type",
        ];

        if reserved.contains(&result.as_str()) {
            result = format!("`{}`", result);
        }

        // If starts with a number, prefix with underscore
        if result.chars().next().map(|c| c.is_numeric()).unwrap_or(false) {
            result = format!("_{}", result);
        }

        result
    }

    /// Extracts the type name from a $ref path (e.g., "#/components/schemas/MyType" -> "MyType")
    pub fn extract_ref_name(ref_path: &str) -> String {
        ref_path
            .rsplit('/')
            .next()
            .unwrap_or(ref_path)
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pascal_case() {
        assert_eq!(NameConverter::to_pascal_case("my_type_name"), "MyTypeName");
        assert_eq!(NameConverter::to_pascal_case("myTypeName"), "MyTypeName");
        assert_eq!(NameConverter::to_pascal_case("MyTypeName"), "MyTypeName");
    }

    #[test]
    fn test_camel_case() {
        assert_eq!(NameConverter::to_camel_case("my_type_name"), "myTypeName");
        assert_eq!(NameConverter::to_camel_case("MyTypeName"), "myTypeName");
    }

    #[test]
    fn test_reserved_keywords() {
        assert_eq!(NameConverter::to_valid_swift_identifier("class"), "`class`");
        assert_eq!(NameConverter::to_valid_swift_identifier("type"), "`type`");
        assert_eq!(
            NameConverter::to_valid_swift_identifier("myProperty"),
            "myProperty"
        );
    }

    #[test]
    fn test_extract_ref() {
        assert_eq!(
            NameConverter::extract_ref_name("#/components/schemas/MyType"),
            "MyType"
        );
    }
}
