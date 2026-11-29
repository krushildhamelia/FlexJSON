use crate::error::ParseWarning;
use crate::types::{make_literal_string, make_member, Fragment, MemberNode, ParseNode};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
    CData(String),
}

#[derive(Debug, Clone)]
pub struct XmlElement {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}

impl XmlElement {
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn child_elements(&self) -> impl Iterator<Item = &XmlElement> {
        self.children.iter().filter_map(|c| match c {
            XmlNode::Element(el) => Some(el),
            _ => None,
        })
    }

    pub fn to_parse_node(&self) -> ParseNode {
        let val = self.value_to_parse_node();
        ParseNode::Object {
            children: vec![make_member(self.name.clone(), val)],
            raw: String::new(),
        }
    }

    fn value_to_parse_node(&self) -> ParseNode {
        let has_attrs = !self.attributes.is_empty();
        let mut child_groups: Vec<(String, Vec<ParseNode>)> = Vec::new();
        let mut group_idx: HashMap<String, usize> = HashMap::new();
        let mut text_parts: Vec<String> = Vec::new();

        for child in &self.children {
            match child {
                XmlNode::Element(el) => {
                    let child_val = el.value_to_parse_node();
                    if let Some(&idx) = group_idx.get(&el.name) {
                        child_groups[idx].1.push(child_val);
                    } else {
                        let idx = child_groups.len();
                        group_idx.insert(el.name.clone(), idx);
                        child_groups.push((el.name.clone(), vec![child_val]));
                    }
                }
                XmlNode::Text(t) => {
                    let trimmed = t.trim();
                    if !trimmed.is_empty() {
                        text_parts.push(trimmed.to_string());
                    }
                }
                XmlNode::CData(c) => {
                    if !c.is_empty() {
                        text_parts.push(c.clone());
                    }
                }
            }
        }

        let has_child_elements = !child_groups.is_empty();

        if !has_attrs && !has_child_elements {
            if text_parts.is_empty() {
                return ParseNode::Null {
                    raw: "null".to_string(),
                };
            }
            if text_parts.len() == 1 {
                return make_literal_string(text_parts.into_iter().next().unwrap());
            }
            return make_literal_string(text_parts.join(" "));
        }

        let mut members: Vec<MemberNode> = Vec::new();

        for (k, v) in &self.attributes {
            members.push(make_member(format!("@{}", k), make_literal_string(v)));
        }

        for (tag_name, mut nodes) in child_groups {
            if nodes.len() == 1 {
                members.push(make_member(tag_name, nodes.pop().unwrap()));
            } else {
                members.push(make_member(
                    tag_name,
                    ParseNode::Array {
                        elements: nodes,
                        raw: String::new(),
                    },
                ));
            }
        }

        if !text_parts.is_empty() {
            if text_parts.len() == 1 {
                members.push(make_member(
                    "#text",
                    make_literal_string(text_parts.into_iter().next().unwrap()),
                ));
            } else {
                members.push(make_member(
                    "#text",
                    ParseNode::Array {
                        elements: text_parts.into_iter().map(make_literal_string).collect(),
                        raw: String::new(),
                    },
                ));
            }
        }

        ParseNode::Object {
            children: members,
            raw: String::new(),
        }
    }
}

pub struct XmlParseOutput {
    pub fragment: Fragment,
    pub element: XmlElement,
    pub warnings: Vec<String>,
}

pub fn parse_xml_document(input: &str) -> Result<XmlElement, String> {
    let mut parser = XmlParser::new(input);
    parser.skip_misc();
    let el = parser.parse_element()?.ok_or_else(|| "No root XML element found".to_string())?;
    Ok(el)
}

pub fn extract_and_parse_xml(input: &str) -> (Vec<XmlParseOutput>, Vec<ParseWarning>) {
    let mut outputs = Vec::new();
    let mut warnings = Vec::new();
    let mut pos = 0usize;
    let bytes = input.as_bytes();

    while pos < bytes.len() {
        // Find next '<' that could start an XML element or declaration
        let rel = match input[pos..].find('<') {
            Some(r) => r,
            None => break,
        };
        let candidate_start = pos + rel;
        let rest = &input[candidate_start..];

        let looks_like_xml = rest.starts_with("<?")
            || rest.starts_with("<!--")
            || rest.starts_with("<!DOCTYPE")
            || rest.starts_with("<!doctype")
            || starts_with_open_tag(rest);

        if !looks_like_xml {
            pos = candidate_start + 1;
            continue;
        }

        let mut parser = XmlParser::new_at(input, candidate_start);
        parser.skip_misc();
        let elem_start = parser.pos;
        if elem_start >= input.len() || !starts_with_open_tag(&input[elem_start..]) {
            pos = elem_start.max(candidate_start + 1);
            continue;
        }

        match parser.parse_element() {
            Ok(Some(element)) => {
                let end_offset = parser.pos;
                let (start_line, start_col) = line_col_at(input, candidate_start);
                let frag_idx = outputs.len();
                for w in &parser.warnings {
                    warnings.push(ParseWarning {
                        fragment_index: frag_idx,
                        offset: candidate_start,
                        line: start_line,
                        col: start_col,
                        code: "XML_WARNING".to_string(),
                        message: w.clone(),
                    });
                }
                outputs.push(XmlParseOutput {
                    fragment: Fragment {
                        raw: input[candidate_start..end_offset].to_string(),
                        start_offset: candidate_start,
                        end_offset,
                        start_line,
                        start_col,
                        fragment_type: "xml".to_string(),
                    },
                    element,
                    warnings: parser.warnings,
                });
                pos = end_offset.max(candidate_start + 1);
            }
            Ok(None) | Err(_) => {
                pos = candidate_start + 1;
            }
        }
    }

    (outputs, warnings)
}

pub fn looks_like_xml_input(input: &str) -> bool {
    let trimmed = input.trim_start();
    if trimmed.starts_with("<?xml")
        || trimmed.starts_with("<!DOCTYPE")
        || trimmed.starts_with("<!doctype")
        || starts_with_open_tag(trimmed)
    {
        return true;
    }
    if trimmed.starts_with("<!--") {
        if let Some(end) = trimmed.find("-->") {
            let after = trimmed[end + 3..].trim_start();
            return after.starts_with("<?xml") || starts_with_open_tag(after);
        }
    }
    false
}

pub fn contains_xml_fragment(input: &str) -> bool {
    let mut search_from = 0;
    while let Some(rel) = input[search_from..].find('<') {
        let idx = search_from + rel;
        let rest = &input[idx..];
        if rest.starts_with("<?xml") || starts_with_open_tag(rest) {
            if let Some(gt) = rest.find('>') {
                let tag_header = &rest[1..gt];
                let tag_name = tag_header
                    .trim_end_matches('/')
                    .split(|c: char| c.is_whitespace())
                    .next()
                    .unwrap_or("");
                if !tag_name.is_empty() {
                    if tag_header.ends_with('/') {
                        return true;
                    }
                    let close_pat = format!("</{}", tag_name);
                    if rest[gt + 1..].contains(&close_pat) {
                        return true;
                    }
                }
            }
        }
        search_from = idx + 1;
    }
    false
}

fn starts_with_open_tag(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() < 3 || bytes[0] != b'<' {
        return false;
    }
    let next = bytes[1];
    next.is_ascii_alphabetic() || next == b'_'
}

fn is_name_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.' || b == b':'
}

fn line_col_at(input: &str, offset: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (idx, ch) in input.char_indices() {
        if idx >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

struct XmlParser<'a> {
    input: &'a str,
    bytes: &'a [u8],
    pos: usize,
    warnings: Vec<String>,
}

impl<'a> XmlParser<'a> {
    fn new(input: &'a str) -> Self {
        Self::new_at(input, 0)
    }

    fn new_at(input: &'a str, pos: usize) -> Self {
        Self {
            input,
            bytes: input.as_bytes(),
            pos,
            warnings: Vec::new(),
        }
    }

    fn rest(&self) -> &'a str {
        &self.input[self.pos..]
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn skip_misc(&mut self) {
        loop {
            self.skip_ws();
            let rest = self.rest();
            if rest.starts_with("<?") {
                if let Some(end) = rest.find("?>") {
                    self.pos += end + 2;
                    continue;
                } else {
                    self.pos = self.bytes.len();
                    break;
                }
            } else if rest.starts_with("<!--") {
                if let Some(end) = rest.find("-->") {
                    self.pos += end + 3;
                    continue;
                } else {
                    self.pos = self.bytes.len();
                    break;
                }
            } else if rest.starts_with("<!DOCTYPE") || rest.starts_with("<!doctype") || rest.starts_with("<!ENTITY") {
                self.skip_doctype();
                continue;
            }
            break;
        }
    }

    fn skip_doctype(&mut self) {
        let mut depth = 0usize;
        let mut in_quote: Option<u8> = None;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            if let Some(q) = in_quote {
                if b == q {
                    in_quote = None;
                }
            } else {
                match b {
                    b'"' | b'\'' => in_quote = Some(b),
                    b'[' => depth += 1,
                    b']' => depth = depth.saturating_sub(1),
                    b'>' if depth == 0 => break,
                    _ => {}
                }
            }
        }
    }

    fn parse_name(&mut self) -> Option<String> {
        let start = self.pos;
        if self.pos < self.bytes.len()
            && (self.bytes[self.pos].is_ascii_alphabetic()
                || self.bytes[self.pos] == b'_'
                || self.bytes[self.pos] == b':')
        {
            self.pos += 1;
            while self.pos < self.bytes.len() && is_name_char(self.bytes[self.pos]) {
                self.pos += 1;
            }
            Some(self.input[start..self.pos].to_string())
        } else {
            None
        }
    }

    fn parse_element(&mut self) -> Result<Option<XmlElement>, String> {
        self.skip_misc();
        if self.pos >= self.bytes.len() || self.bytes[self.pos] != b'<' {
            return Ok(None);
        }
        if self.rest().starts_with("</") {
            return Ok(None);
        }

        self.pos += 1; // consume '<'
        let name = match self.parse_name() {
            Some(n) => n,
            None => return Err("Invalid XML tag name".to_string()),
        };

        let mut attributes = Vec::new();
        let mut self_closing = false;

        loop {
            self.skip_ws();
            if self.pos >= self.bytes.len() {
                self.warnings.push(format!("Unclosed start tag <{}>", name));
                break;
            }
            if self.rest().starts_with("/>") {
                self.pos += 2;
                self_closing = true;
                break;
            }
            if self.bytes[self.pos] == b'>' {
                self.pos += 1;
                break;
            }

            if let Some(attr_name) = self.parse_name() {
                self.skip_ws();
                let attr_val = if self.pos < self.bytes.len() && self.bytes[self.pos] == b'=' {
                    self.pos += 1;
                    self.skip_ws();
                    self.parse_attr_value()
                } else {
                    "true".to_string()
                };
                attributes.push((attr_name, attr_val));
            } else {
                // Skip unexpected byte inside tag header to avoid infinite loop
                self.pos += 1;
            }
        }

        let mut children = Vec::new();
        if !self_closing {
            loop {
                if self.pos >= self.bytes.len() {
                    self.warnings.push(format!("Missing closing tag </{}>", name));
                    break;
                }
                let rest = self.rest();
                if rest.starts_with("</") {
                    let close_start = self.pos;
                    self.pos += 2;
                    self.skip_ws();
                    let close_name = self.parse_name().unwrap_or_default();
                    self.skip_ws();
                    if self.pos < self.bytes.len() && self.bytes[self.pos] == b'>' {
                        self.pos += 1;
                    }
                    if close_name == name {
                        break;
                    } else if close_name.is_empty() {
                        self.warnings.push(format!("Malformed closing tag for <{}>", name));
                        break;
                    } else {
                        // Mismatched closing tag: restore pos if it belongs to an ancestor or warn and close
                        self.warnings.push(format!(
                            "Mismatched closing tag </{}> while parsing <{}>",
                            close_name, name
                        ));
                        // If we didn't match, rewind so parent might match, UNLESS parent wouldn't match.
                        // Actually, breaking out and letting caller check if needed, or rewinding:
                        // Simple heuristic: rewind only if close_name isn't empty; wait if parent matches it, parent consumes it!
                        self.pos = close_start;
                        break;
                    }
                } else if rest.starts_with("<!--") {
                    if let Some(end) = rest.find("-->") {
                        self.pos += end + 3;
                    } else {
                        self.pos = self.bytes.len();
                    }
                } else if rest.starts_with("<![CDATA[") {
                    let cdata_start = self.pos + 9;
                    if let Some(end) = self.input[cdata_start..].find("]]>") {
                        let cdata_text = &self.input[cdata_start..cdata_start + end];
                        children.push(XmlNode::CData(cdata_text.to_string()));
                        self.pos = cdata_start + end + 3;
                    } else {
                        children.push(XmlNode::CData(self.input[cdata_start..].to_string()));
                        self.pos = self.bytes.len();
                    }
                } else if rest.starts_with("<?") {
                    if let Some(end) = rest.find("?>") {
                        self.pos += end + 2;
                    } else {
                        self.pos = self.bytes.len();
                    }
                } else if rest.starts_with('<') {
                    if starts_with_open_tag(rest) {
                        if let Ok(Some(child)) = self.parse_element() {
                            children.push(XmlNode::Element(child));
                        } else {
                            self.pos += 1;
                        }
                    } else {
                        // Stray '<' treated as text
                        children.push(XmlNode::Text("<".to_string()));
                        self.pos += 1;
                    }
                } else {
                    let next_lt = rest.find('<').unwrap_or(rest.len());
                    let raw_text = &rest[..next_lt];
                    self.pos += next_lt;
                    let decoded = unescape_xml_entities(raw_text);
                    if !decoded.is_empty() {
                        children.push(XmlNode::Text(decoded));
                    }
                }
            }
        }

        Ok(Some(XmlElement {
            name,
            attributes,
            children,
        }))
    }

    fn parse_attr_value(&mut self) -> String {
        if self.pos >= self.bytes.len() {
            return String::new();
        }
        let quote = self.bytes[self.pos];
        if quote == b'"' || quote == b'\'' {
            self.pos += 1;
            let start = self.pos;
            while self.pos < self.bytes.len() && self.bytes[self.pos] != quote {
                self.pos += 1;
            }
            let val = &self.input[start..self.pos];
            if self.pos < self.bytes.len() && self.bytes[self.pos] == quote {
                self.pos += 1;
            }
            unescape_xml_entities(val)
        } else {
            let start = self.pos;
            while self.pos < self.bytes.len()
                && !self.bytes[self.pos].is_ascii_whitespace()
                && self.bytes[self.pos] != b'>'
                && !self.rest().starts_with("/>")
            {
                self.pos += 1;
            }
            unescape_xml_entities(&self.input[start..self.pos])
        }
    }
}

pub fn unescape_xml_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        if let Some(semi) = rest.find(';') {
            let entity = &rest[1..semi];
            let replaced = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(std::char::from_u32)
                }
                _ if entity.starts_with('#') => entity[1..]
                    .parse::<u32>()
                    .ok()
                    .and_then(std::char::from_u32),
                _ => None,
            };
            if let Some(ch) = replaced {
                out.push(ch);
                rest = &rest[semi + 1..];
            } else {
                out.push('&');
                rest = &rest[1..];
            }
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

pub fn escape_xml_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}
