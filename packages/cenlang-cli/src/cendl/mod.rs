use tree_sitter::{Node};

/// The root container for the parsed document.
#[derive(Debug, Clone)]
pub struct SourceFile {
    pub entries: Vec<Entry>,
}

/// A key-value pair where the key is optional.
#[derive(Debug, Clone)]
pub struct Entry {
    pub key: Option<String>,
    pub value: Value,
}

/// The core polymorphic data types found in the tree.
#[derive(Debug, Clone)]
pub enum Value {
    /// A simple identifier (e.g., name [0,0]-[0,4])
    Name(String),
    /// Numeric or version strings (e.g., 1.2.3 or 100)
    Number(String),
    /// A nested collection of entries
    Content(Vec<Entry>),
    /// A tag structure: <name> body </name>
    Tag(Box<Tag>),
    /// Specialized string types (Literal, Block, Data)
    Text(StringContent),
}

/// Represents the structure of a Tag.
#[derive(Debug, Clone)]
pub struct Tag {
    pub name: Option<String>,
    pub body: Value,
}

/// Variants for string-like data.
#[derive(Debug, Clone)]
pub enum StringContent {
    /// Standard quoted literal: "hello"
    Literal(String),
    /// Multi-line text block: ''' hello '''
    Block(String),
    /// Tagged data blocks: @json{ "key": "val" }json
    Data {
        tag_type: String,
        content: String,
    },
}

pub struct DocParser<'a> {
    source: &'a str,
}

impl<'a> DocParser<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source }
    }

    /// Entry point: parses the root `source_file` node.
    pub fn parse(&self, root: Node) -> SourceFile {
        let mut entries = Vec::new();
        let mut cursor = root.walk();

        for child in root.children(&mut cursor) {
            match child.kind() {
                "entry" => entries.push(self.parse_entry(child)),
                // Comments are ignored in the final AST based on your structs
                "line_comment" | "long_comment" => continue,
                _ => continue,
            }
        }

        SourceFile { entries }
    }

    fn parse_entry(&self, node: Node) -> Entry {
        let key = node.child_by_field_name("key")
            .map(|n| self.get_text(n));
        
        // The CST shows 'value' can be a name, group, tag, number, or string
        let value_node = node.child_by_field_name("value")
            .expect("Entry must have a value");

        Entry {
            key,
            value: self.parse_value(value_node),
        }
    }

    fn parse_value(&self, node: Node) -> Value {
        match node.kind() {
            "name" => Value::Name(self.get_text(node)),
            "number" => Value::Number(self.get_text(node)),
            "group" => {
                let mut entries = Vec::new();
                let mut cursor = node.walk();
                for child in node.children(&mut cursor) {
                    if child.kind() == "entry" {
                        entries.push(self.parse_entry(child));
                    }
                }
                Value::Content(entries)
            }
            "tag" => {
                // 'tag' contains 'simple_tag', 'anon_tag', or 'short_tag'
                let specific_tag = node.named_child(0).unwrap();
                Value::Tag(Box::new(self.parse_tag(specific_tag)))
            }
            "string" => {
                let inner = node.named_child(0).unwrap();
                Value::Text(self.parse_string_content(inner))
            }
            _ => Value::Name(self.get_text(node)), // Fallback
        }
    }

    fn parse_tag(&self, node: Node) -> Tag {
        let name = match node.kind() {
            "anon_tag" => None,
            _ => node.child_by_field_name("tag_name").map(|n| self.get_text(n)),
        };

        // Tags can contain a 'content', a 'group', or a 'name' as their body
        let body = if let Some(content_node) = node.child_by_field_name("content") {
            self.parse_value(content_node)
        } else if let Some(group_node) = node.child_by_field_name("group") {
            self.parse_value(group_node)
        } else {
            // Default empty content if nothing matches
            Value::Content(vec![])
        };

        Tag { name, body }
    }

    fn parse_string_content(&self, node: Node) -> StringContent {
        match node.kind() {
            "literal" => StringContent::Literal(self.get_text(node).trim_matches('"').to_string()),
            "block" => StringContent::Block(self.get_text(node)),
            "data" => {
                let tag_type = node.child_by_field_name("tag_type")
                    .map(|n| self.get_text(n))
                    .unwrap_or_default();
                let content = node.child_by_field_name("data_content")
                    .map(|n| self.get_text(n))
                    .unwrap_or_default();
                StringContent::Data { tag_type, content }
            }
            _ => StringContent::Literal(self.get_text(node)),
        }
    }

    fn get_text(&self, node: Node) -> String {
        node.utf8_text(self.source.as_bytes())
            .unwrap_or("")
            .to_string()
    }
}