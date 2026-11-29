use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum QuoteStyle {
    Double,
    Single,
    Backtick,
    None,
    Literal,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind")]
pub enum ParseNode {
    #[serde(rename = "object")]
    Object { children: Vec<MemberNode>, raw: String },
    #[serde(rename = "array")]
    Array { elements: Vec<ParseNode>, raw: String },
    #[serde(rename = "string")]
    String { value: String, #[serde(rename = "quoteStyle")] quote_style: QuoteStyle, raw: String },
    #[serde(rename = "number")]
    Number { value: f64, raw: String },
    #[serde(rename = "boolean")]
    Boolean { value: bool, raw: String },
    #[serde(rename = "null")]
    Null { raw: String },
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MemberNode {
    pub key: ParseNode,
    pub separator: String,
    pub value: ParseNode,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fragment {
    pub raw: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub start_line: usize,
    pub start_col: usize,
    #[serde(rename = "type")]
    pub fragment_type: String, // "object" | "array" | "xml" | "fix" | "scalar"
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum InputFormat {
    #[default]
    Auto,
    Json,
    Xml,
    Fix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixParseOptions {
    #[serde(default)]
    pub include_tag_numbers: bool,
    #[serde(default = "default_true")]
    pub include_enum_descriptions: bool,
    #[serde(default)]
    pub sectioned: bool,
    #[serde(default)]
    pub fix_version_override: Option<String>,
    #[serde(default)]
    pub fix_app_version_override: Option<String>,
}

fn default_true() -> bool {
    true
}

impl Default for FixParseOptions {
    fn default() -> Self {
        Self {
            include_tag_numbers: false,
            include_enum_descriptions: true,
            sectioned: false,
            fix_version_override: None,
            fix_app_version_override: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ParseOptions {
    #[serde(default)]
    pub format: InputFormat,
    #[serde(default)]
    pub fix_options: FixParseOptions,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnknownFixTag {
    pub tag: u32,
    pub sample_value: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FragmentMeta {
    pub format: String, // "json" | "xml" | "fix"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_app_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_msg_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_msg_name: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown_fix_tags: Vec<UnknownFixTag>,
}

pub fn make_literal_string(value: impl Into<String>) -> ParseNode {
    let s = value.into();
    ParseNode::String {
        raw: s.clone(),
        value: s,
        quote_style: QuoteStyle::Literal,
    }
}

pub fn make_member(key: impl Into<String>, value: ParseNode) -> MemberNode {
    MemberNode {
        key: make_literal_string(key),
        separator: ":".to_string(),
        value,
        raw: String::new(),
    }
}
