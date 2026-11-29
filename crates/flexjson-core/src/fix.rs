use crate::error::ParseWarning;
use crate::fix_dict::{FixDictionaryRegistry, GroupSpec, ResolvedFixView};
use crate::types::{
    make_literal_string, make_member, FixParseOptions, Fragment, FragmentMeta, MemberNode,
    ParseNode, UnknownFixTag,
};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Debug, Clone)]
struct FixPair {
    tag: Option<u32>,
    raw_tag: String,
    value: String,
}

pub struct FixParseOutput {
    pub fragment: Fragment,
    pub tree: ParseNode,
    pub meta: FragmentMeta,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FixDelimiter {
    Soh,
    Pipe,
    EscapedU0001,
    EscapedX01,
    CaretA,
}

impl FixDelimiter {
    fn as_str(&self) -> &'static str {
        match self {
            FixDelimiter::Soh => "\x01",
            FixDelimiter::Pipe => "|",
            FixDelimiter::EscapedU0001 => "\\u0001",
            FixDelimiter::EscapedX01 => "\\x01",
            FixDelimiter::CaretA => "^A",
        }
    }
}

pub fn looks_like_fix_input(input: &str) -> bool {
    if let Some(idx) = find_begin_string_start(input) {
        let after = &input[idx..];
        return detect_delimiter_after_tag8(after).is_some();
    }
    false
}

fn find_begin_string_start(s: &str) -> Option<usize> {
    let mut pos = 0;
    while let Some(rel) = s[pos..].find("8=FIX") {
        let abs = pos + rel;
        // Must be at start or preceded by whitespace, delimiter, ':', or non-alnum
        let valid_prefix = abs == 0
            || !s.as_bytes()[abs - 1].is_ascii_alphanumeric();
        if valid_prefix {
            return Some(abs);
        }
        pos = abs + 5;
    }
    None
}

fn detect_delimiter_after_tag8(s: &str) -> Option<FixDelimiter> {
    // Expect s starts with "8=FIX..."
    let rest = &s[2..]; // after "8="
    let limit = rest.len().min(32);
    let slice = &rest[..limit];
    for (i, ch) in slice.char_indices() {
        if ch == '\x01' {
            return Some(FixDelimiter::Soh);
        }
        if ch == '|' {
            return Some(FixDelimiter::Pipe);
        }
        if slice[i..].starts_with("\\u0001") {
            return Some(FixDelimiter::EscapedU0001);
        }
        if slice[i..].starts_with("\\x01") {
            return Some(FixDelimiter::EscapedX01);
        }
        if slice[i..].starts_with("^A") {
            return Some(FixDelimiter::CaretA);
        }
        if ch == '\n' || ch == '\r' {
            break;
        }
    }
    None
}

fn detect_delimiter_general(s: &str) -> FixDelimiter {
    if s.contains('\x01') {
        FixDelimiter::Soh
    } else if s.contains('|') {
        FixDelimiter::Pipe
    } else if s.contains("\\u0001") {
        FixDelimiter::EscapedU0001
    } else if s.contains("\\x01") {
        FixDelimiter::EscapedX01
    } else if s.contains("^A") {
        FixDelimiter::CaretA
    } else {
        FixDelimiter::Pipe
    }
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

fn extract_raw_fix_slices(input: &str, allow_partial: bool) -> Vec<(usize, usize, String)> {
    let mut results = Vec::new();
    let mut search_pos = 0usize;

    while let Some(rel) = find_begin_string_start(&input[search_pos..]) {
        let start = search_pos + rel;
        let rest = &input[start..];
        let delim = match detect_delimiter_after_tag8(rest) {
            Some(d) => d,
            None => {
                search_pos = start + 5;
                continue;
            }
        };
        let d_str = delim.as_str();

        // Determine end of this FIX message:
        // 1. Check if there's another "8=FIX" after start+5
        let next_msg = find_begin_string_start(&rest[5..]).map(|r| 5 + r);
        let max_end_rel = next_msg.unwrap_or(rest.len());
        let bounded = &rest[..max_end_rel];

        // 2. Look for checksum tag `<delim>10=xxx`
        let checksum_marker = format!("{}10=", d_str);
        let mut end_rel = None;

        if let Some(cs_pos) = bounded.find(&checksum_marker) {
            let after_eq = cs_pos + checksum_marker.len();
            let tail = &bounded[after_eq..];
            // Checksum is typically 3 chars followed by delimiter or whitespace/EOL
            if let Some(next_d) = tail.find(d_str) {
                if next_d <= 8 {
                    end_rel = Some(after_eq + next_d + d_str.len());
                }
            }
            if end_rel.is_none() {
                let cs_len = tail
                    .bytes()
                    .take_while(|b| b.is_ascii_alphanumeric())
                    .count();
                end_rel = Some(after_eq + cs_len);
            }
        }

        // 3. If no checksum found, handle single-line log vs multi-line wrapped FIX
        let final_end_rel = if let Some(er) = end_rel {
            er
        } else {
            // Walk lines starting from `start`: continue across newlines only if next line starts with `<digits>=`
            let mut offset = 0usize;
            let mut first_line = true;
            for line in bounded.split_inclusive('\n') {
                let trimmed = line.trim();
                if first_line {
                    first_line = false;
                    offset += line.len();
                    continue;
                }
                if trimmed.is_empty() {
                    break;
                }
                // Check if continuation line starts with `<digits>=`
                let starts_with_tag = trimmed
                    .find('=')
                    .map(|eq| eq > 0 && trimmed[..eq].bytes().all(|b| b.is_ascii_digit()))
                    .unwrap_or(false);
                if starts_with_tag {
                    offset += line.len();
                } else {
                    break;
                }
            }
            offset.min(bounded.len())
        };

        let raw_slice = input[start..start + final_end_rel].trim_end_matches(['\r', '\n']);
        if !raw_slice.is_empty() {
            results.push((start, start + raw_slice.len(), raw_slice.to_string()));
        }
        search_pos = start + final_end_rel.max(5);
    }

    if results.is_empty() && allow_partial {
        // Explicit FIX mode without 8=FIX: split by blank lines or parse line-by-line if each line looks like tag=val
        let mut offset = 0usize;
        let mut current_start: Option<usize> = None;
        let mut current_end = 0usize;
        for line in input.split_inclusive('\n') {
            let trimmed = line.trim();
            let has_kv = trimmed
                .split(|c| c == '\x01' || c == '|')
                .any(|part| {
                    part.find('=')
                        .map(|eq| eq > 0 && part[..eq].trim().bytes().all(|b| b.is_ascii_digit()))
                        .unwrap_or(false)
                });
            if has_kv {
                if current_start.is_none() {
                    current_start = Some(offset);
                }
                current_end = offset + line.trim_end_matches(['\r', '\n']).len();
                // If line ends with checksum `10=...`, flush
                if trimmed.contains("\x0110=") || trimmed.contains("|10=") || trimmed.contains("\\u000110=") {
                    if let Some(s) = current_start.take() {
                        results.push((s, current_end, input[s..current_end].to_string()));
                    }
                }
            } else if let Some(s) = current_start.take() {
                results.push((s, current_end, input[s..current_end].to_string()));
            }
            offset += line.len();
        }
        if let Some(s) = current_start {
            results.push((s, current_end, input[s..current_end].to_string()));
        }
    }

    results
}

fn tokenize_fix_pairs(raw: &str, delim: FixDelimiter) -> Vec<FixPair> {
    let normalized = match delim {
        FixDelimiter::Soh | FixDelimiter::Pipe => None,
        FixDelimiter::EscapedU0001 => Some(raw.replace("\\u0001", "\x01")),
        FixDelimiter::EscapedX01 => Some(raw.replace("\\x01", "\x01")),
        FixDelimiter::CaretA => Some(raw.replace("^A", "\x01")),
    };
    let text = normalized.as_deref().unwrap_or(raw);
    let split_char = match delim {
        FixDelimiter::Pipe => '|',
        _ => '\x01',
    };

    let mut pairs = Vec::new();
    // Split by delimiter, also stripping surrounding newlines/CR between wrapped lines
    for token in text.split(split_char) {
        let cleaned = token.trim_matches(|c| c == '\r' || c == '\n');
        if cleaned.trim().is_empty() {
            continue;
        }
        // Handle case where someone left leading whitespace on a wrapped line
        let part = cleaned.trim_start();
        if let Some(eq) = part.find('=') {
            let raw_tag = part[..eq].trim().to_string();
            let value = part[eq + 1..].to_string();
            let tag = raw_tag.parse::<u32>().ok();
            pairs.push(FixPair {
                tag,
                raw_tag,
                value,
            });
        }
    }
    pairs
}

pub fn extract_and_parse_fix(
    input: &str,
    registry: &FixDictionaryRegistry,
    options: &FixParseOptions,
    allow_partial: bool,
) -> (Vec<FixParseOutput>, Vec<ParseWarning>) {
    let raw_msgs = extract_raw_fix_slices(input, allow_partial);
    let mut outputs = Vec::new();
    let mut warnings = Vec::new();

    for (frag_idx, (start_offset, end_offset, raw)) in raw_msgs.into_iter().enumerate() {
        let (start_line, start_col) = line_col_at(input, start_offset);
        let delim = detect_delimiter_after_tag8(&raw).unwrap_or_else(|| detect_delimiter_general(&raw));
        let pairs = tokenize_fix_pairs(&raw, delim);
        if pairs.is_empty() {
            continue;
        }

        let begin_string = pairs
            .iter()
            .find(|p| p.tag == Some(8))
            .map(|p| p.value.as_str());
        let msg_type = pairs
            .iter()
            .find(|p| p.tag == Some(35))
            .map(|p| p.value.as_str());
        let appl_ver_id = pairs
            .iter()
            .find(|p| p.tag == Some(1128) || p.tag == Some(1137))
            .map(|p| p.value.as_str());

        let view = registry.resolve_for_message(
            begin_string,
            appl_ver_id,
            options.fix_version_override.as_deref(),
            options.fix_app_version_override.as_deref(),
        );

        let groups = view.build_group_lookup(msg_type);
        let header_tags = view.header_tags();
        let trailer_tags = view.trailer_tags();

        let mut parser_ctx = FixMsgBuilder {
            pairs: &pairs,
            view: &view,
            groups: &groups,
            header_tags: &header_tags,
            trailer_tags: &trailer_tags,
            options,
            unknown_tags: BTreeMap::new(),
            warnings: Vec::new(),
        };

        let tree = parser_ctx.build_message_tree();
        let unknown_fix_tags: Vec<UnknownFixTag> = parser_ctx
            .unknown_tags
            .into_iter()
            .map(|(tag, (sample_value, count))| UnknownFixTag {
                tag,
                sample_value,
                count,
            })
            .collect();

        for w in parser_ctx.warnings {
            warnings.push(ParseWarning {
                fragment_index: frag_idx,
                offset: start_offset,
                line: start_line,
                col: start_col,
                code: w.0,
                message: w.1,
            });
        }

        for unk in &unknown_fix_tags {
            warnings.push(ParseWarning {
                fragment_index: frag_idx,
                offset: start_offset,
                line: start_line,
                col: start_col,
                code: "UNKNOWN_FIX_TAG".to_string(),
                message: format!("Unknown FIX tag {} (value: {})", unk.tag, unk.sample_value),
            });
        }

        let fix_msg_name = msg_type.and_then(|mt| {
            view.lookup_message(mt)
                .map(|m| m.name.clone())
                .or_else(|| {
                    view.lookup_field(35)
                        .and_then(|f| f.values.get(mt).cloned())
                })
        });

        let meta = FragmentMeta {
            format: "fix".to_string(),
            root_name: fix_msg_name.clone(),
            fix_version: Some(view.version_id.clone()),
            fix_app_version: view.app_version_id.clone(),
            fix_msg_type: msg_type.map(|s| s.to_string()),
            fix_msg_name,
            unknown_fix_tags,
        };

        outputs.push(FixParseOutput {
            fragment: Fragment {
                raw,
                start_offset,
                end_offset,
                start_line,
                start_col,
                fragment_type: "fix".to_string(),
            },
            tree,
            meta,
        });
    }

    (outputs, warnings)
}

struct FixMsgBuilder<'a> {
    pairs: &'a [FixPair],
    view: &'a ResolvedFixView<'a>,
    groups: &'a HashMap<u32, GroupSpec>,
    header_tags: &'a HashSet<u32>,
    trailer_tags: &'a HashSet<u32>,
    options: &'a FixParseOptions,
    unknown_tags: BTreeMap<u32, (String, usize)>,
    warnings: Vec<(String, String)>,
}

impl<'a> FixMsgBuilder<'a> {
    fn format_key(&mut self, pair: &FixPair) -> String {
        if let Some(tag) = pair.tag {
            if let Some(def) = self.view.lookup_field(tag) {
                if self.options.include_tag_numbers {
                    format!("{} ({})", def.name, tag)
                } else {
                    def.name.clone()
                }
            } else {
                let entry = self
                    .unknown_tags
                    .entry(tag)
                    .or_insert_with(|| (pair.value.clone(), 0));
                entry.1 += 1;
                format!("Unknown ({})", tag)
            }
        } else {
            pair.raw_tag.clone()
        }
    }

    fn format_value(&self, pair: &FixPair) -> ParseNode {
        if self.options.include_enum_descriptions {
            if let Some(tag) = pair.tag {
                if let Some(def) = self.view.lookup_field(tag) {
                    if let Some(desc) = def.values.get(&pair.value) {
                        if !desc.is_empty() {
                            return make_literal_string(format!("{} ({})", pair.value, desc));
                        }
                    }
                }
            }
        }
        make_literal_string(&pair.value)
    }

    fn build_message_tree(&mut self) -> ParseNode {
        let mut header_members = Vec::new();
        let mut body_members = Vec::new();
        let mut trailer_members = Vec::new();
        let mut flat_members = Vec::new();

        let mut idx = 0usize;
        let mut in_body_or_trailer = false;

        while idx < self.pairs.len() {
            let pair = &self.pairs[idx];
            let tag_opt = pair.tag;
            let key = self.format_key(pair);

            let group_spec_opt = tag_opt.and_then(|t| self.resolve_group_spec(t, idx));
            let member = if let Some(spec) = group_spec_opt {
                let expected_count = pair.value.trim().parse::<usize>().unwrap_or(0);
                idx += 1;
                let group_array = self.parse_repeating_group(&spec, expected_count, &mut idx);
                make_member(key, group_array)
            } else {
                let val = self.format_value(pair);
                idx += 1;
                make_member(key, val)
            };

            if self.options.sectioned {
                if let Some(t) = tag_opt {
                    if self.trailer_tags.contains(&t) {
                        in_body_or_trailer = true;
                        trailer_members.push(member);
                    } else if !in_body_or_trailer && self.header_tags.contains(&t) {
                        header_members.push(member);
                    } else {
                        in_body_or_trailer = true;
                        body_members.push(member);
                    }
                } else {
                    in_body_or_trailer = true;
                    body_members.push(member);
                }
            } else {
                flat_members.push(member);
            }
        }

        if self.options.sectioned {
            let mut root = Vec::new();
            if !header_members.is_empty() {
                root.push(make_member(
                    "header",
                    ParseNode::Object {
                        children: header_members,
                        raw: String::new(),
                    },
                ));
            }
            if !body_members.is_empty() {
                root.push(make_member(
                    "body",
                    ParseNode::Object {
                        children: body_members,
                        raw: String::new(),
                    },
                ));
            }
            if !trailer_members.is_empty() {
                root.push(make_member(
                    "trailer",
                    ParseNode::Object {
                        children: trailer_members,
                        raw: String::new(),
                    },
                ));
            }
            ParseNode::Object {
                children: root,
                raw: String::new(),
            }
        } else {
            ParseNode::Object {
                children: flat_members,
                raw: String::new(),
            }
        }
    }

    fn resolve_group_spec(&self, tag: u32, idx: usize) -> Option<GroupSpec> {
        if let Some(spec) = self.groups.get(&tag) {
            // If spec has delim_tag == None, try inferring from next pair
            if spec.delim_tag.is_none() {
                let mut cloned = spec.clone();
                if let Some(next_tag) = self.pairs.get(idx + 1).and_then(|p| p.tag) {
                    cloned.delim_tag = Some(next_tag);
                    cloned.member_tags.insert(next_tag);
                }
                return Some(cloned);
            }
            return Some(spec.clone());
        }
        // Fallback: if field is typed NUMINGROUP in dictionary, infer delimiter from next tag
        if let Some(def) = self.view.lookup_field(tag) {
            if def.field_type.eq_ignore_ascii_case("NUMINGROUP") {
                let delim_tag = self.pairs.get(idx + 1).and_then(|p| p.tag);
                let mut member_tags = HashSet::new();
                if let Some(dt) = delim_tag {
                    member_tags.insert(dt);
                }
                return Some(GroupSpec {
                    count_tag: tag,
                    count_name: def.name.clone(),
                    delim_tag,
                    member_tags,
                    nested_groups: HashMap::new(),
                });
            }
        }
        None
    }

    fn parse_repeating_group(
        &mut self,
        spec: &GroupSpec,
        expected_count: usize,
        idx: &mut usize,
    ) -> ParseNode {
        if expected_count == 0 {
            return ParseNode::Array {
                elements: Vec::new(),
                raw: String::new(),
            };
        }

        let delim_tag = match spec.delim_tag {
            Some(d) => d,
            None => {
                return ParseNode::Array {
                    elements: Vec::new(),
                    raw: String::new(),
                }
            }
        };

        let inferred_mode = spec.member_tags.len() <= 1 && spec.nested_groups.is_empty();
        let mut entries: Vec<Vec<MemberNode>> = Vec::new();
        let mut seen_in_current: HashSet<u32> = HashSet::new();

        while *idx < self.pairs.len() {
            let pair = &self.pairs[*idx];
            let Some(t) = pair.tag else {
                break;
            };

            if t == delim_tag {
                if !entries.is_empty() && entries.len() >= expected_count {
                    // Already collected expected entries, and delim_tag usually wouldn't repeat unless extra entry;
                    // Check if delim_tag belongs to outer scope? Delimiter tags are unique to their group in FIX,
                    // so if another delim_tag appears, either count was wrong or it's an extra entry.
                    // Break if we've reached expected_count and it wasn't expected.
                    break;
                }
                entries.push(Vec::new());
                seen_in_current.clear();
                seen_in_current.insert(t);
                let key = self.format_key(pair);
                let val = self.format_value(pair);
                entries.last_mut().unwrap().push(make_member(key, val));
                *idx += 1;
                continue;
            }

            if entries.is_empty() {
                // Group count was > 0, but first tag is not delim_tag
                self.warnings.push((
                    "FIX_GROUP_DELIMITER".to_string(),
                    format!(
                        "Repeating group {} ({}) expected delimiter tag {}, found {}",
                        spec.count_name, spec.count_tag, delim_tag, t
                    ),
                ));
                break;
            }

            // Nested group inside this entry?
            if let Some(nested_spec) = spec.nested_groups.get(&t) {
                let nested_count = pair.value.trim().parse::<usize>().unwrap_or(0);
                let key = self.format_key(pair);
                *idx += 1;
                let mut resolved_nested = nested_spec.clone();
                if resolved_nested.delim_tag.is_none() {
                    if let Some(nt) = self.pairs.get(*idx).and_then(|p| p.tag) {
                        resolved_nested.delim_tag = Some(nt);
                        resolved_nested.member_tags.insert(nt);
                    }
                }
                let nested_arr = self.parse_repeating_group(&resolved_nested, nested_count, idx);
                entries
                    .last_mut()
                    .unwrap()
                    .push(make_member(key, nested_arr));
                seen_in_current.insert(t);
                continue;
            }

            if spec.member_tags.contains(&t) {
                if seen_in_current.contains(&t) && entries.len() >= expected_count {
                    break;
                }
                seen_in_current.insert(t);
                let key = self.format_key(pair);
                let val = self.format_value(pair);
                entries.last_mut().unwrap().push(make_member(key, val));
                *idx += 1;
                continue;
            }

            // Trailer tag always ends a repeating group
            if self.trailer_tags.contains(&t) {
                break;
            }

            let is_known_field = self.view.lookup_field(t).is_some();

            if inferred_mode {
                // Inferred NUMINGROUP mode (no <group> definition): stop if tag already seen in entry,
                // or if we already reached expected_count and hit a tag that looks like outer/header/trailer
                if seen_in_current.contains(&t) || (entries.len() >= expected_count && is_known_field) {
                    break;
                }
                if let Some(sub_spec) = self.resolve_group_spec(t, *idx) {
                    let sub_count = pair.value.trim().parse::<usize>().unwrap_or(0);
                    let key = self.format_key(pair);
                    *idx += 1;
                    let sub_arr = self.parse_repeating_group(&sub_spec, sub_count, idx);
                    entries.last_mut().unwrap().push(make_member(key, sub_arr));
                    seen_in_current.insert(t);
                    continue;
                }
                seen_in_current.insert(t);
                let key = self.format_key(pair);
                let val = self.format_value(pair);
                entries.last_mut().unwrap().push(make_member(key, val));
                *idx += 1;
                continue;
            }

            if !is_known_field {
                // Unknown/custom tag inside message: if we haven't finished expected_count entries
                // OR delim_tag appears again before trailer, keep it inside this group entry!
                let more_delims_ahead = entries.len() < expected_count
                    && self.pairs[*idx + 1..]
                        .iter()
                        .take_while(|p| p.tag.map(|pt| !self.trailer_tags.contains(&pt)).unwrap_or(true))
                        .any(|p| p.tag == Some(delim_tag));

                if entries.len() < expected_count || more_delims_ahead {
                    let key = self.format_key(pair);
                    let val = self.format_value(pair);
                    entries.last_mut().unwrap().push(make_member(key, val));
                    *idx += 1;
                    continue;
                }
            }

            // Known outer tag (not in this group) -> repeating group ended
            break;
        }

        if entries.len() != expected_count {
            self.warnings.push((
                "FIX_GROUP_COUNT_MISMATCH".to_string(),
                format!(
                    "Repeating group {} ({}) declared {} entries, parsed {}",
                    spec.count_name,
                    spec.count_tag,
                    expected_count,
                    entries.len()
                ),
            ));
        }

        let elements = entries
            .into_iter()
            .map(|members| ParseNode::Object {
                children: members,
                raw: String::new(),
            })
            .collect();

        ParseNode::Array {
            elements,
            raw: String::new(),
        }
    }
}
