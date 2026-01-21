// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use super::NameConverter;
use crate::domain::entities::TypeMapping;
use openapiv3::{ReferenceOr, Schema, SchemaKind, Type, VariantOrUnknownOrEmpty};

/// Service for mapping OpenAPI types to abstract TypeMapping.
pub struct TypeMapper;

impl TypeMapper {
    /// Maps an OpenAPI Schema to a TypeMapping
    pub fn map_schema(schema: &Schema) -> TypeMapping {
        Self::map_schema_kind(&schema.schema_kind)
    }

    /// Maps an OpenAPI SchemaKind to a TypeMapping
    pub fn map_schema_kind(kind: &SchemaKind) -> TypeMapping {
        match kind {
            SchemaKind::Type(type_info) => Self::map_type(type_info),
            SchemaKind::OneOf { .. } => TypeMapping::any(),
            SchemaKind::AnyOf { .. } => TypeMapping::any(),
            SchemaKind::AllOf { .. } => TypeMapping::any(),
            SchemaKind::Not { .. } => TypeMapping::any(),
            SchemaKind::Any(_) => TypeMapping::any(),
        }
    }

    /// Maps an OpenAPI Type to a TypeMapping
    fn map_type(type_info: &Type) -> TypeMapping {
        match type_info {
            Type::String(string_type) => {
                match &string_type.format {
                    VariantOrUnknownOrEmpty::Item(format) => match format {
                        openapiv3::StringFormat::DateTime => TypeMapping::custom("Date"),
                        openapiv3::StringFormat::Date => TypeMapping::custom("Date"),
                        openapiv3::StringFormat::Byte => TypeMapping::custom("Data"),
                        openapiv3::StringFormat::Binary => TypeMapping::custom("Data"),
                        openapiv3::StringFormat::Password => TypeMapping::string(),
                    },
                    VariantOrUnknownOrEmpty::Unknown(format_str) => {
                        match format_str.as_str() {
                            "uuid" => TypeMapping::custom("UUID"),
                            "uri" => TypeMapping::custom("URL"),
                            _ => TypeMapping::string(),
                        }
                    }
                    VariantOrUnknownOrEmpty::Empty => TypeMapping::string(),
                }
            }
            Type::Number(_) => TypeMapping::number(),
            Type::Integer(int_type) => {
                match &int_type.format {
                    VariantOrUnknownOrEmpty::Item(format) => match format {
                        openapiv3::IntegerFormat::Int32 => TypeMapping::integer(),
                        openapiv3::IntegerFormat::Int64 => TypeMapping::integer64(),
                    },
                    VariantOrUnknownOrEmpty::Unknown(_) => TypeMapping::integer(),
                    VariantOrUnknownOrEmpty::Empty => TypeMapping::integer(),
                }
            }
            Type::Boolean(_) => TypeMapping::boolean(),
            Type::Object(obj_type) => {
                if let Some(additional) = &obj_type.additional_properties {
                    match additional {
                        openapiv3::AdditionalProperties::Any(true) => {
                            TypeMapping::dictionary(TypeMapping::string(), TypeMapping::any())
                        }
                        openapiv3::AdditionalProperties::Schema(schema_ref) => {
                            let value_type = Self::map_reference_or_schema(schema_ref);
                            TypeMapping::dictionary(TypeMapping::string(), value_type)
                        }
                        _ => TypeMapping::any(),
                    }
                } else {
                    TypeMapping::any()
                }
            }
            Type::Array(array_type) => {
                if let Some(items) = &array_type.items {
                    let item_type = Self::map_reference_or(items);
                    TypeMapping::array(item_type)
                } else {
                    TypeMapping::array(TypeMapping::any())
                }
            }
        }
    }

    /// Maps a ReferenceOr<Box<Schema>> to a TypeMapping
    pub fn map_reference_or(reference_or: &ReferenceOr<Box<Schema>>) -> TypeMapping {
        match reference_or {
            ReferenceOr::Reference { reference } => {
                let type_name = NameConverter::extract_ref_name(reference);
                TypeMapping::custom(&NameConverter::to_pascal_case(&type_name))
            }
            ReferenceOr::Item(schema) => Self::map_schema(schema),
        }
    }

    /// Maps a ReferenceOr<Schema> (non-boxed) to a TypeMapping
    pub fn map_reference_or_schema(reference_or: &ReferenceOr<Schema>) -> TypeMapping {
        match reference_or {
            ReferenceOr::Reference { reference } => {
                let type_name = NameConverter::extract_ref_name(reference);
                TypeMapping::custom(&NameConverter::to_pascal_case(&type_name))
            }
            ReferenceOr::Item(schema) => Self::map_schema(schema),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_mapping() {
        let type_mapping = TypeMapping::string();
        assert_eq!(type_mapping.to_swift_type(), "String");
    }

    #[test]
    fn test_array_mapping() {
        let type_mapping = TypeMapping::array(TypeMapping::string());
        assert_eq!(type_mapping.to_swift_type(), "[String]");
    }

    #[test]
    fn test_optional_mapping() {
        let type_mapping = TypeMapping::string().optional();
        assert_eq!(type_mapping.to_swift_type(), "String?");
    }
}
