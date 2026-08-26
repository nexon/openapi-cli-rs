// Copyright (c) 2025 alberto.lagos
//
// Created: January 17, 2025

use crate::domain::entities::{Property, Schema};
use crate::domain::ports::{SpecInfo, SpecReader, SpecReaderError, SpecResult};
use crate::domain::services::{NameConverter, TypeMapper};
use openapiv3::{OpenAPI, ReferenceOr, SchemaKind, Type};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub struct OpenApiParser {
    /// Cache of all schemas from all files, keyed by their reference path
    schema_cache: HashMap<String, openapiv3::Schema>,
}

impl OpenApiParser {
    pub fn new() -> Self {
        Self {
            schema_cache: HashMap::new(),
        }
    }

    /// Builds a cache of all schemas from all files in a directory
    fn build_schema_cache(&mut self, dir: &Path) -> Result<(), SpecReaderError> {
        self.schema_cache.clear();

        let entries = fs::read_dir(dir).map_err(|e| {
            SpecReaderError::FileReadError(format!(
                "Failed to read directory {}: {}",
                dir.display(),
                e
            ))
        })?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let ext = path.extension().and_then(|s| s.to_str());
                if matches!(ext, Some("yaml") | Some("yml") | Some("json")) {
                    if let Ok(spec) = self.parse_openapi_file(&path) {
                        let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                        self.cache_schemas_from_spec(&spec, file_name);
                    }
                }
            }
        }

        Ok(())
    }

    /// Parses an OpenAPI file and returns the spec
    fn parse_openapi_file(&self, path: &Path) -> Result<OpenAPI, SpecReaderError> {
        let content = fs::read_to_string(path)
            .map_err(|e| SpecReaderError::FileReadError(format!("{}: {}", path.display(), e)))?;

        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            serde_json::from_str(&content)
                .map_err(|e| SpecReaderError::ParseError(format!("{}: {}", path.display(), e)))
        } else {
            serde_yaml::from_str(&content)
                .map_err(|e| SpecReaderError::ParseError(format!("{}: {}", path.display(), e)))
        }
    }

    /// Caches all schemas from a spec
    fn cache_schemas_from_spec(&mut self, spec: &OpenAPI, file_name: &str) {
        if let Some(components) = &spec.components {
            for (name, schema_ref) in &components.schemas {
                if let ReferenceOr::Item(schema) = schema_ref {
                    // Store with multiple key formats for flexible lookup:
                    // 1. Just the schema name
                    self.schema_cache.insert(name.clone(), schema.clone());
                    // 2. Full local ref path
                    let local_ref = format!("#/components/schemas/{}", name);
                    self.schema_cache.insert(local_ref, schema.clone());
                    // 3. File-based ref path
                    let file_ref = format!("{}#/components/schemas/{}", file_name, name);
                    self.schema_cache.insert(file_ref, schema.clone());
                }
            }
        }
    }

    /// Resolves a $ref to an actual schema
    fn resolve_ref(&self, reference: &str) -> Option<&openapiv3::Schema> {
        // Try exact match first
        if let Some(schema) = self.schema_cache.get(reference) {
            return Some(schema);
        }

        // Try extracting just the schema name from the ref
        let schema_name = NameConverter::extract_ref_name(reference);
        self.schema_cache.get(&schema_name)
    }

    fn parse_schemas_from_spec(&self, spec: &OpenAPI) -> Vec<Schema> {
        let mut schemas = Vec::new();

        if let Some(components) = &spec.components {
            for (name, schema_ref) in &components.schemas {
                if let Some(schema) = self.parse_schema_ref(name, schema_ref) {
                    schemas.push(schema);
                }
            }
        }

        schemas
    }

    /// Finds and adds schemas that are referenced via $ref but not defined in the current spec
    /// This is done recursively to handle nested references
    fn add_referenced_schemas(&self, _spec: &OpenAPI, schemas: &mut Vec<Schema>) {
        let mut seen_names: std::collections::HashSet<String> =
            schemas.iter().map(|s| s.name.clone()).collect();

        // Collect all references from already-parsed schemas
        let mut pending_refs: Vec<String> = Vec::new();
        for schema in schemas.iter() {
            for prop in &schema.properties {
                // Check if this property references another type
                let type_name = &prop.type_mapping.base_type;
                if !seen_names.contains(type_name) && self.schema_cache.contains_key(type_name) {
                    pending_refs.push(type_name.clone());
                }
            }
        }

        // Process pending refs recursively
        while let Some(ref_name) = pending_refs.pop() {
            let pascal_name = NameConverter::to_pascal_case(&ref_name);

            if seen_names.contains(&pascal_name) {
                continue;
            }

            // Try to resolve from cache and generate
            if let Some(resolved_schema) = self.schema_cache.get(&ref_name) {
                if let Some(schema) = self.parse_openapi_schema(&ref_name, resolved_schema) {
                    seen_names.insert(schema.name.clone());

                    // Check for more nested references in this schema
                    for prop in &schema.properties {
                        let type_name = &prop.type_mapping.base_type;
                        if !seen_names.contains(type_name)
                            && self.schema_cache.contains_key(type_name)
                        {
                            pending_refs.push(type_name.clone());
                        }
                    }

                    schemas.push(schema);
                }
            }
        }
    }

    fn parse_schema_ref(
        &self,
        name: &str,
        schema_ref: &ReferenceOr<openapiv3::Schema>,
    ) -> Option<Schema> {
        match schema_ref {
            ReferenceOr::Item(openapi_schema) => self.parse_openapi_schema(name, openapi_schema),
            ReferenceOr::Reference { reference } => {
                // Try to resolve the reference from the cache
                if let Some(resolved_schema) = self.resolve_ref(reference) {
                    self.parse_openapi_schema(name, resolved_schema)
                } else {
                    None
                }
            }
        }
    }

    fn parse_openapi_schema(
        &self,
        name: &str,
        openapi_schema: &openapiv3::Schema,
    ) -> Option<Schema> {
        let pascal_name = NameConverter::to_pascal_case(name);
        let description = openapi_schema.schema_data.description.clone();

        match &openapi_schema.schema_kind {
            SchemaKind::Type(Type::Object(obj)) => {
                let mut schema = Schema::new_object(pascal_name, name.to_string());
                if let Some(desc) = description {
                    schema = schema.with_description(desc);
                }

                let mut properties = Vec::new();
                for (prop_name, prop_schema) in &obj.properties {
                    let property = self.parse_property(prop_name, prop_schema, &obj.required);
                    properties.push(property);
                }

                Some(schema.with_properties(properties))
            }
            SchemaKind::AllOf { .. } => {
                let mut schema = Schema::new_object(pascal_name, name.to_string());
                if let Some(desc) = description {
                    schema = schema.with_description(desc);
                }

                let mut properties = Vec::new();
                self.collect_allof_properties(openapi_schema, &mut properties);

                Some(schema.with_properties(properties))
            }
            SchemaKind::Type(Type::String(string_type)) => {
                if !string_type.enumeration.is_empty() {
                    let values: Vec<String> = string_type
                        .enumeration
                        .iter()
                        .filter_map(|v| v.clone())
                        .collect();
                    let mut schema = Schema::new_string_enum(pascal_name, name.to_string(), values);
                    if let Some(desc) = description {
                        schema = schema.with_description(desc);
                    }
                    Some(schema)
                } else {
                    None // Skip simple type aliases for now
                }
            }
            _ => None,
        }
    }

    /// Recursively flattens an object schema's properties into `out`, descending into
    /// `allOf` members (both inline and `$ref`) so composed schemas merge into one
    /// property list instead of being dropped.
    fn collect_allof_properties(&self, schema: &openapiv3::Schema, out: &mut Vec<Property>) {
        match &schema.schema_kind {
            SchemaKind::Type(Type::Object(obj)) => {
                for (prop_name, prop_schema) in &obj.properties {
                    out.push(self.parse_property(prop_name, prop_schema, &obj.required));
                }
            }
            SchemaKind::AllOf { all_of } => {
                for member in all_of {
                    let resolved = match member {
                        ReferenceOr::Item(member_schema) => Some(member_schema),
                        ReferenceOr::Reference { reference } => self.resolve_ref(reference),
                    };
                    if let Some(member_schema) = resolved {
                        self.collect_allof_properties(member_schema, out);
                    }
                }
            }
            _ => {}
        }
    }

    fn parse_property(
        &self,
        name: &str,
        schema_ref: &ReferenceOr<Box<openapiv3::Schema>>,
        required: &[String],
    ) -> Property {
        let camel_name = NameConverter::to_camel_case(name);
        let safe_name = NameConverter::to_valid_swift_identifier(&camel_name);
        let type_mapping = TypeMapper::map_reference_or(schema_ref);
        let is_optional = !required.contains(&name.to_string());

        let mut property = Property::new(safe_name, name.to_string(), type_mapping);
        if is_optional {
            property = property.optional();
        }

        // Extract description if available
        if let ReferenceOr::Item(schema) = schema_ref {
            if let Some(desc) = &schema.schema_data.description {
                property = property.with_description(desc.clone());
            }
        }

        property
    }
}

impl Default for OpenApiParser {
    fn default() -> Self {
        Self::new()
    }
}

impl SpecReader for OpenApiParser {
    fn read_spec(&self, path: &Path) -> Result<SpecResult, SpecReaderError> {
        // Build cache from sibling files to resolve external $ref
        let mut parser = OpenApiParser::new();

        if let Some(parent_dir) = path.parent() {
            // Build cache from all files in the same directory
            let _ = parser.build_schema_cache(parent_dir);
        }

        let spec = parser.parse_openapi_file(path)?;
        let mut schemas = parser.parse_schemas_from_spec(&spec);

        // Also include referenced schemas from other files (like shared.yaml)
        // that are used but not defined in this file
        parser.add_referenced_schemas(&spec, &mut schemas);

        // Extract spec info
        let info = SpecInfo {
            title: spec.info.title.clone(),
            version: spec.info.version.clone(),
        };

        Ok(SpecResult { schemas, info })
    }

    fn read_specs_from_dir(&self, dir: &Path) -> Result<SpecResult, SpecReaderError> {
        // Create a mutable copy to build the cache
        let mut parser = OpenApiParser::new();
        parser.build_schema_cache(dir)?;

        let mut all_schemas = Vec::new();
        let mut seen_names = std::collections::HashSet::new();
        let mut combined_info = SpecInfo::default();

        let entries = fs::read_dir(dir).map_err(|e| {
            SpecReaderError::FileReadError(format!(
                "Failed to read directory {}: {}",
                dir.display(),
                e
            ))
        })?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let ext = path.extension().and_then(|s| s.to_str());
                if matches!(ext, Some("yaml") | Some("yml") | Some("json")) {
                    match parser.parse_openapi_file(&path) {
                        Ok(spec) => {
                            // Use first spec's info as the combined info
                            if combined_info.title.is_empty() {
                                combined_info.title = spec.info.title.clone();
                                combined_info.version = spec.info.version.clone();
                            }

                            for schema in parser.parse_schemas_from_spec(&spec) {
                                // Avoid duplicates (shared schemas may appear in multiple files)
                                if seen_names.insert(schema.name.clone()) {
                                    all_schemas.push(schema);
                                }
                            }
                        }
                        Err(e) => eprintln!("Warning: Failed to parse {}: {}", path.display(), e),
                    }
                }
            }
        }

        Ok(SpecResult {
            schemas: all_schemas,
            info: combined_info,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_spec(yaml: &str) -> Vec<Schema> {
        let spec: OpenAPI = serde_yaml::from_str(yaml).unwrap();
        let mut parser = OpenApiParser::new();
        parser.cache_schemas_from_spec(&spec, "test.yaml");
        parser.parse_schemas_from_spec(&spec)
    }

    #[test]
    fn test_allof_flattens_properties_from_referenced_and_inline_schemas() {
        let yaml = r#"
openapi: 3.0.0
info:
  title: Test
  version: "1.0"
paths: {}
components:
  schemas:
    Base:
      type: object
      required: [id]
      properties:
        id:
          type: string
    Extended:
      allOf:
        - $ref: '#/components/schemas/Base'
        - type: object
          required: [name]
          properties:
            name:
              type: string
            nickname:
              type: string
"#;
        let schemas = parse_spec(yaml);
        let extended = schemas
            .iter()
            .find(|s| s.name == "Extended")
            .expect("Extended schema (defined via allOf) should not be dropped");

        let names: Vec<&str> = extended.properties.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"id"), "should inherit id from $ref'd Base via allOf");
        assert!(names.contains(&"name"), "should include inline allOf member properties");
        assert!(names.contains(&"nickname"));

        let id_prop = extended.properties.iter().find(|p| p.name == "id").unwrap();
        assert!(!id_prop.is_optional, "id is required on Base");

        let nickname_prop = extended
            .properties
            .iter()
            .find(|p| p.name == "nickname")
            .unwrap();
        assert!(nickname_prop.is_optional, "nickname is not in the required list");
    }
}
