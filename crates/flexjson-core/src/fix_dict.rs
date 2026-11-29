use crate::fix_builtin;
use crate::xml::{escape_xml_attr, parse_xml_document, XmlElement};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixFieldDef {
    pub tag: u32,
    pub name: String,
    #[serde(default = "default_field_type")]
    pub field_type: String,
    #[serde(default)]
    pub values: HashMap<String, String>,
    #[serde(default)]
    pub is_custom: bool,
}

fn default_field_type() -> String {
    "STRING".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FixLayoutItem {
    Field {
        name: String,
        #[serde(default)]
        required: bool,
    },
    Group {
        name: String,
        #[serde(default)]
        required: bool,
        #[serde(default)]
        items: Vec<FixLayoutItem>,
    },
    Component {
        name: String,
        #[serde(default)]
        required: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixMessageDef {
    pub name: String,
    pub msg_type: String,
    #[serde(default)]
    pub msg_cat: String,
    #[serde(default)]
    pub items: Vec<FixLayoutItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixDictionary {
    pub id: String,
    #[serde(default = "default_fix_type")]
    pub fix_type: String,
    #[serde(default = "default_major")]
    pub major: u32,
    #[serde(default)]
    pub minor: u32,
    #[serde(default)]
    pub service_pack: u32,
    #[serde(default)]
    pub source: String, // "builtin" | "official" | "uploaded" | "modified"
    #[serde(default, serialize_with = "serialize_u32_map")]
    pub fields_by_tag: HashMap<u32, FixFieldDef>,
    #[serde(default)]
    pub fields_by_name: HashMap<String, u32>,
    #[serde(default)]
    pub header: Vec<FixLayoutItem>,
    #[serde(default)]
    pub trailer: Vec<FixLayoutItem>,
    #[serde(default)]
    pub messages: HashMap<String, FixMessageDef>,
    #[serde(default)]
    pub components: HashMap<String, Vec<FixLayoutItem>>,
}

fn serialize_u32_map<S, V>(map: &HashMap<u32, V>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
    V: serde::Serialize,
{
    use serde::ser::SerializeMap;
    let mut ser_map = serializer.serialize_map(Some(map.len()))?;
    for (k, v) in map {
        ser_map.serialize_entry(&k.to_string(), v)?;
    }
    ser_map.end()
}

fn default_fix_type() -> String {
    "FIX".to_string()
}

fn default_major() -> u32 {
    4
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFixField {
    pub tag: u32,
    pub name: String,
    #[serde(default = "default_field_type")]
    pub field_type: String,
    #[serde(default)]
    pub values: HashMap<String, String>,
    /// "*" or specific dictionary id like "FIX.4.4", "FIXT.1.1", "FIX.5.0SP2"
    #[serde(default = "default_target_dict")]
    pub target_dictionary: String,
    /// Optional ordered member tag numbers if field_type == "NUMINGROUP" (first is delimiter tag)
    #[serde(default)]
    pub group_member_tags: Vec<u32>,
}

fn default_target_dict() -> String {
    "*".to_string()
}

#[derive(Debug, Clone)]
pub struct GroupSpec {
    pub count_tag: u32,
    pub count_name: String,
    pub delim_tag: Option<u32>,
    pub member_tags: HashSet<u32>,
    pub nested_groups: HashMap<u32, GroupSpec>,
}

pub fn normalize_fix_version_id(raw: &str) -> String {
    let s = raw.trim();
    if s.eq_ignore_ascii_case("FIX.T.1.1")
        || s.eq_ignore_ascii_case("FIXT.1.1")
        || s.eq_ignore_ascii_case("FIXT11")
        || s.eq_ignore_ascii_case("FIXT1.1")
    {
        return "FIXT.1.1".to_string();
    }
    if s.eq_ignore_ascii_case("FIX40") || s.eq_ignore_ascii_case("FIX.4.0") {
        return "FIX.4.0".to_string();
    }
    if s.eq_ignore_ascii_case("FIX41") || s.eq_ignore_ascii_case("FIX.4.1") {
        return "FIX.4.1".to_string();
    }
    if s.eq_ignore_ascii_case("FIX42") || s.eq_ignore_ascii_case("FIX.4.2") {
        return "FIX.4.2".to_string();
    }
    if s.eq_ignore_ascii_case("FIX43") || s.eq_ignore_ascii_case("FIX.4.3") {
        return "FIX.4.3".to_string();
    }
    if s.eq_ignore_ascii_case("FIX44") || s.eq_ignore_ascii_case("FIX.4.4") {
        return "FIX.4.4".to_string();
    }
    if s.eq_ignore_ascii_case("FIX50") || s.eq_ignore_ascii_case("FIX.5.0") {
        return "FIX.5.0".to_string();
    }
    if s.eq_ignore_ascii_case("FIX50SP1") || s.eq_ignore_ascii_case("FIX.5.0SP1") || s.eq_ignore_ascii_case("FIX.5.0.SP1") {
        return "FIX.5.0SP1".to_string();
    }
    if s.eq_ignore_ascii_case("FIX50SP2") || s.eq_ignore_ascii_case("FIX.5.0SP2") || s.eq_ignore_ascii_case("FIX.5.0.SP2") {
        return "FIX.5.0SP2".to_string();
    }
    s.to_string()
}

pub fn appl_ver_id_to_version(code: &str) -> Option<&'static str> {
    match code.trim() {
        "2" | "FIX40" | "FIX.4.0" => Some("FIX.4.0"),
        "3" | "FIX41" | "FIX.4.1" => Some("FIX.4.1"),
        "4" | "FIX42" | "FIX.4.2" => Some("FIX.4.2"),
        "5" | "FIX43" | "FIX.4.3" => Some("FIX.4.3"),
        "6" | "FIX44" | "FIX.4.4" => Some("FIX.4.4"),
        "7" | "FIX50" | "FIX.5.0" => Some("FIX.5.0"),
        "8" | "FIX50SP1" | "FIX.5.0SP1" | "FIX50_SP1" => Some("FIX.5.0SP1"),
        "9" | "FIX50SP2" | "FIX.5.0SP2" | "FIX50_SP2" => Some("FIX.5.0SP2"),
        _ => None,
    }
}

impl FixDictionary {
    pub fn from_quickfix_xml(xml: &str) -> Result<Self, String> {
        let root = parse_xml_document(xml)?;
        if root.name != "fix" {
            return Err(format!("Expected root <fix> element, found <{}>", root.name));
        }

        let fix_type = root.attr("type").unwrap_or("FIX").to_string();
        let major: u32 = root
            .attr("major")
            .and_then(|s| s.parse().ok())
            .unwrap_or(4);
        let minor: u32 = root
            .attr("minor")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let service_pack: u32 = root
            .attr("servicepack")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let id = if fix_type.eq_ignore_ascii_case("FIXT") {
            format!("FIXT.{}.{}", major, minor)
        } else if service_pack > 0 {
            format!("{}.{}.{}SP{}", fix_type, major, minor, service_pack)
        } else {
            format!("{}.{}.{}", fix_type, major, minor)
        };

        let mut fields_by_tag = HashMap::new();
        let mut fields_by_name = HashMap::new();
        let mut header = Vec::new();
        let mut trailer = Vec::new();
        let mut messages = HashMap::new();
        let mut components = HashMap::new();

        for section in root.child_elements() {
            match section.name.as_str() {
                "header" => {
                    header = parse_layout_items(section);
                }
                "trailer" => {
                    trailer = parse_layout_items(section);
                }
                "messages" => {
                    for msg_el in section.child_elements() {
                        if msg_el.name == "message" {
                            let msg_name = msg_el.attr("name").unwrap_or("").to_string();
                            let msg_type = msg_el.attr("msgtype").unwrap_or("").to_string();
                            let msg_cat = msg_el.attr("msgcat").unwrap_or("app").to_string();
                            if !msg_type.is_empty() {
                                messages.insert(
                                    msg_type.clone(),
                                    FixMessageDef {
                                        name: msg_name,
                                        msg_type,
                                        msg_cat,
                                        items: parse_layout_items(msg_el),
                                    },
                                );
                            }
                        }
                    }
                }
                "components" => {
                    for comp_el in section.child_elements() {
                        if comp_el.name == "component" {
                            if let Some(comp_name) = comp_el.attr("name") {
                                components.insert(comp_name.to_string(), parse_layout_items(comp_el));
                            }
                        }
                    }
                }
                "fields" => {
                    for field_el in section.child_elements() {
                        if field_el.name == "field" {
                            let tag_opt = field_el.attr("number").and_then(|s| s.parse::<u32>().ok());
                            let name_opt = field_el.attr("name");
                            if let (Some(tag), Some(name)) = (tag_opt, name_opt) {
                                let field_type = field_el.attr("type").unwrap_or("STRING").to_string();
                                let mut values = HashMap::new();
                                for val_el in field_el.child_elements() {
                                    if val_el.name == "value" {
                                        if let Some(e) = val_el.attr("enum") {
                                            let desc = val_el.attr("description").unwrap_or("").to_string();
                                            values.insert(e.to_string(), desc);
                                        }
                                    }
                                }
                                let def = FixFieldDef {
                                    tag,
                                    name: name.to_string(),
                                    field_type,
                                    values,
                                    is_custom: false,
                                };
                                fields_by_name.insert(name.to_string(), tag);
                                fields_by_tag.insert(tag, def);
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if fields_by_tag.is_empty() {
            return Err("No <fields> definitions found in QuickFIX XML".to_string());
        }

        Ok(FixDictionary {
            id,
            fix_type,
            major,
            minor,
            service_pack,
            source: "uploaded".to_string(),
            fields_by_tag,
            fields_by_name,
            header,
            trailer,
            messages,
            components,
        })
    }

    pub fn to_quickfix_xml(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "<fix type='{}' major='{}' minor='{}' servicepack='{}'>\n",
            escape_xml_attr(&self.fix_type),
            self.major,
            self.minor,
            self.service_pack
        ));

        out.push_str("  <header>\n");
        write_layout_items(&self.header, 4, &mut out);
        out.push_str("  </header>\n");

        out.push_str("  <messages>\n");
        let mut msg_list: Vec<&FixMessageDef> = self.messages.values().collect();
        msg_list.sort_by(|a, b| a.msg_type.cmp(&b.msg_type));
        for msg in msg_list {
            out.push_str(&format!(
                "    <message name='{}' msgtype='{}' msgcat='{}'>\n",
                escape_xml_attr(&msg.name),
                escape_xml_attr(&msg.msg_type),
                escape_xml_attr(&msg.msg_cat)
            ));
            write_layout_items(&msg.items, 6, &mut out);
            out.push_str("    </message>\n");
        }
        out.push_str("  </messages>\n");

        out.push_str("  <trailer>\n");
        write_layout_items(&self.trailer, 4, &mut out);
        out.push_str("  </trailer>\n");

        out.push_str("  <components>\n");
        let mut comp_names: Vec<&String> = self.components.keys().collect();
        comp_names.sort();
        for cname in comp_names {
            out.push_str(&format!("    <component name='{}'>\n", escape_xml_attr(cname)));
            if let Some(items) = self.components.get(cname) {
                write_layout_items(items, 6, &mut out);
            }
            out.push_str("    </component>\n");
        }
        out.push_str("  </components>\n");

        out.push_str("  <fields>\n");
        let mut fields: Vec<&FixFieldDef> = self.fields_by_tag.values().collect();
        fields.sort_by_key(|f| f.tag);
        for field in fields {
            if field.values.is_empty() {
                out.push_str(&format!(
                    "    <field number='{}' name='{}' type='{}' />\n",
                    field.tag,
                    escape_xml_attr(&field.name),
                    escape_xml_attr(&field.field_type)
                ));
            } else {
                out.push_str(&format!(
                    "    <field number='{}' name='{}' type='{}'>\n",
                    field.tag,
                    escape_xml_attr(&field.name),
                    escape_xml_attr(&field.field_type)
                ));
                let mut vals: Vec<(&String, &String)> = field.values.iter().collect();
                vals.sort_by(|a, b| a.0.cmp(b.0));
                for (k, v) in vals {
                    out.push_str(&format!(
                        "      <value enum='{}' description='{}' />\n",
                        escape_xml_attr(k),
                        escape_xml_attr(v)
                    ));
                }
                out.push_str("    </field>\n");
            }
        }
        out.push_str("  </fields>\n");
        out.push_str("</fix>\n");
        out
    }

    pub fn rebuild_name_index(&mut self) {
        self.fields_by_name.clear();
        for (tag, def) in &self.fields_by_tag {
            self.fields_by_name.insert(def.name.clone(), *tag);
        }
    }

    pub fn apply_custom_fields(&mut self, custom_fields: &[CustomFixField]) {
        for cf in custom_fields {
            let matches_target = cf.target_dictionary == "*"
                || normalize_fix_version_id(&cf.target_dictionary) == normalize_fix_version_id(&self.id)
                || cf.target_dictionary == self.id;
            if !matches_target {
                continue;
            }
            self.fields_by_tag.insert(
                cf.tag,
                FixFieldDef {
                    tag: cf.tag,
                    name: cf.name.clone(),
                    field_type: cf.field_type.clone(),
                    values: cf.values.clone(),
                    is_custom: true,
                },
            );
            self.fields_by_name.insert(cf.name.clone(), cf.tag);
        }
    }
}

fn parse_layout_items(el: &XmlElement) -> Vec<FixLayoutItem> {
    let mut items = Vec::new();
    for child in el.child_elements() {
        let required = child
            .attr("required")
            .map(|r| r.eq_ignore_ascii_case("Y") || r.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        match child.name.as_str() {
            "field" => {
                if let Some(name) = child.attr("name") {
                    items.push(FixLayoutItem::Field {
                        name: name.to_string(),
                        required,
                    });
                }
            }
            "group" => {
                if let Some(name) = child.attr("name") {
                    items.push(FixLayoutItem::Group {
                        name: name.to_string(),
                        required,
                        items: parse_layout_items(child),
                    });
                }
            }
            "component" => {
                if let Some(name) = child.attr("name") {
                    items.push(FixLayoutItem::Component {
                        name: name.to_string(),
                        required,
                    });
                }
            }
            _ => {}
        }
    }
    items
}

fn write_layout_items(items: &[FixLayoutItem], indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    for item in items {
        match item {
            FixLayoutItem::Field { name, required } => {
                out.push_str(&format!(
                    "{}<field name='{}' required='{}' />\n",
                    pad,
                    escape_xml_attr(name),
                    if *required { "Y" } else { "N" }
                ));
            }
            FixLayoutItem::Component { name, required } => {
                out.push_str(&format!(
                    "{}<component name='{}' required='{}' />\n",
                    pad,
                    escape_xml_attr(name),
                    if *required { "Y" } else { "N" }
                ));
            }
            FixLayoutItem::Group {
                name,
                required,
                items: sub,
            } => {
                out.push_str(&format!(
                    "{}<group name='{}' required='{}'>\n",
                    pad,
                    escape_xml_attr(name),
                    if *required { "Y" } else { "N" }
                ));
                write_layout_items(sub, indent + 2, out);
                out.push_str(&format!("{}</group>\n", pad));
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct FixDictionaryRegistry {
    pub dictionaries: HashMap<String, FixDictionary>,
    pub custom_fields: Vec<CustomFixField>,
}

impl Default for FixDictionaryRegistry {
    fn default() -> Self {
        Self::with_builtins()
    }
}

impl FixDictionaryRegistry {
    pub fn with_builtins() -> Self {
        let dictionaries = fix_builtin::build_builtin_dictionaries();
        Self {
            dictionaries,
            custom_fields: Vec::new(),
        }
    }

    pub fn register_dictionary(&mut self, mut dict: FixDictionary) {
        dict.rebuild_name_index();
        let key = normalize_fix_version_id(&dict.id);
        dict.id = key.clone();
        self.dictionaries.insert(key, dict);
    }

    pub fn register_xml(&mut self, xml: &str, override_id: Option<&str>) -> Result<FixDictionary, String> {
        let mut dict = FixDictionary::from_quickfix_xml(xml)?;
        if let Some(ov) = override_id {
            let trimmed = ov.trim();
            if !trimmed.is_empty() {
                dict.id = normalize_fix_version_id(trimmed);
            }
        }
        self.register_dictionary(dict.clone());
        Ok(dict)
    }

    pub fn remove_dictionary(&mut self, id: &str) {
        let key = normalize_fix_version_id(id);
        self.dictionaries.remove(&key);
        // Restore builtin if it was a builtin ID
        let builtins = fix_builtin::build_builtin_dictionaries();
        if let Some(b) = builtins.get(&key) {
            self.dictionaries.insert(key, b.clone());
        }
    }

    pub fn set_custom_fields(&mut self, fields: Vec<CustomFixField>) {
        self.custom_fields = fields;
    }

    pub fn export_dictionary_xml(&self, id: &str) -> Result<String, String> {
        let key = normalize_fix_version_id(id);
        let mut dict = self
            .dictionaries
            .get(&key)
            .cloned()
            .ok_or_else(|| format!("Dictionary '{}' not found", id))?;
        dict.apply_custom_fields(&self.custom_fields);
        Ok(dict.to_quickfix_xml())
    }

    pub fn resolve_for_message<'a>(
        &'a self,
        begin_string: Option<&str>,
        appl_ver_id: Option<&str>,
        version_override: Option<&str>,
        app_override: Option<&str>,
    ) -> ResolvedFixView<'a> {
        let raw_ver = version_override
            .filter(|s| !s.trim().is_empty())
            .or(begin_string)
            .unwrap_or("FIX.4.4");
        let version_id = normalize_fix_version_id(raw_ver);

        let transport_dict = self
            .dictionaries
            .get(&version_id)
            .or_else(|| self.dictionaries.get("FIX.4.4"));

        let is_fixt = version_id == "FIXT.1.1" || version_id.starts_with("FIXT");

        let app_version_id = if is_fixt {
            let app_id = app_override
                .filter(|s| !s.trim().is_empty())
                .map(normalize_fix_version_id)
                .or_else(|| {
                    appl_ver_id
                        .and_then(appl_ver_id_to_version)
                        .map(|s| s.to_string())
                })
                .unwrap_or_else(|| "FIX.5.0SP2".to_string());
            Some(app_id)
        } else {
            None
        };

        let app_dict = app_version_id
            .as_ref()
            .and_then(|id| {
                self.dictionaries
                    .get(id)
                    .or_else(|| self.dictionaries.get("FIX.5.0SP2"))
                    .or_else(|| self.dictionaries.get("FIX.5.0"))
                    .or_else(|| self.dictionaries.get("FIX.4.4"))
            });

        // Build custom field lookup matching this version (or app_version)
        let mut custom_by_tag: HashMap<u32, FixFieldDef> = HashMap::new();
        let mut custom_groups: HashMap<u32, GroupSpec> = HashMap::new();

        for cf in &self.custom_fields {
            let norm_target = normalize_fix_version_id(&cf.target_dictionary);
            let applies = cf.target_dictionary == "*"
                || norm_target == version_id
                || app_version_id.as_ref().map(|a| a == &norm_target).unwrap_or(false);
            if applies {
                custom_by_tag.insert(
                    cf.tag,
                    FixFieldDef {
                        tag: cf.tag,
                        name: cf.name.clone(),
                        field_type: cf.field_type.clone(),
                        values: cf.values.clone(),
                        is_custom: true,
                    },
                );
                if cf.field_type.eq_ignore_ascii_case("NUMINGROUP") && !cf.group_member_tags.is_empty() {
                    let delim_tag = Some(cf.group_member_tags[0]);
                    let member_tags: HashSet<u32> = cf.group_member_tags.iter().copied().collect();
                    custom_groups.insert(
                        cf.tag,
                        GroupSpec {
                            count_tag: cf.tag,
                            count_name: cf.name.clone(),
                            delim_tag,
                            member_tags,
                            nested_groups: HashMap::new(),
                        },
                    );
                }
            }
        }

        ResolvedFixView {
            version_id,
            app_version_id,
            transport_dict,
            app_dict,
            custom_by_tag,
            custom_groups,
        }
    }
}

pub struct ResolvedFixView<'a> {
    pub version_id: String,
    pub app_version_id: Option<String>,
    pub transport_dict: Option<&'a FixDictionary>,
    pub app_dict: Option<&'a FixDictionary>,
    pub custom_by_tag: HashMap<u32, FixFieldDef>,
    pub custom_groups: HashMap<u32, GroupSpec>,
}

impl<'a> ResolvedFixView<'a> {
    pub fn lookup_field(&self, tag: u32) -> Option<&FixFieldDef> {
        if let Some(cf) = self.custom_by_tag.get(&tag) {
            return Some(cf);
        }
        if let Some(app) = self.app_dict {
            if let Some(f) = app.fields_by_tag.get(&tag) {
                return Some(f);
            }
        }
        if let Some(tr) = self.transport_dict {
            if let Some(f) = tr.fields_by_tag.get(&tag) {
                return Some(f);
            }
        }
        None
    }

    pub fn lookup_tag_by_name(&self, name: &str) -> Option<u32> {
        for (t, def) in &self.custom_by_tag {
            if def.name == name {
                return Some(*t);
            }
        }
        if let Some(app) = self.app_dict {
            if let Some(t) = app.fields_by_name.get(name) {
                return Some(*t);
            }
        }
        if let Some(tr) = self.transport_dict {
            if let Some(t) = tr.fields_by_name.get(name) {
                return Some(*t);
            }
        }
        None
    }

    pub fn lookup_message(&self, msg_type: &str) -> Option<&FixMessageDef> {
        if let Some(tr) = self.transport_dict {
            if let Some(m) = tr.messages.get(msg_type) {
                return Some(m);
            }
        }
        if let Some(app) = self.app_dict {
            if let Some(m) = app.messages.get(msg_type) {
                return Some(m);
            }
        }
        None
    }

    pub fn header_tags(&self) -> HashSet<u32> {
        let mut set = HashSet::new();
        if let Some(tr) = self.transport_dict {
            self.collect_direct_field_tags(&tr.header, tr, &mut set, &mut HashSet::new());
        }
        // Standard header tags fallback
        for t in [8, 9, 35, 49, 56, 115, 128, 90, 91, 34, 50, 142, 57, 143, 116, 144, 129, 145, 43, 97, 52, 122, 212, 213, 347, 369, 627, 628, 629, 630, 1128, 1129, 1156] {
            set.insert(t);
        }
        set
    }

    pub fn trailer_tags(&self) -> HashSet<u32> {
        let mut set = HashSet::new();
        if let Some(tr) = self.transport_dict {
            self.collect_direct_field_tags(&tr.trailer, tr, &mut set, &mut HashSet::new());
        }
        for t in [93, 89, 10] {
            set.insert(t);
        }
        set
    }

    fn collect_direct_field_tags(
        &self,
        items: &[FixLayoutItem],
        dict: &FixDictionary,
        out: &mut HashSet<u32>,
        visited: &mut HashSet<String>,
    ) {
        for item in items {
            match item {
                FixLayoutItem::Field { name, .. } => {
                    if let Some(t) = dict.fields_by_name.get(name).copied().or_else(|| self.lookup_tag_by_name(name)) {
                        out.insert(t);
                    }
                }
                FixLayoutItem::Group { name, items: sub, .. } => {
                    if let Some(t) = dict.fields_by_name.get(name).copied().or_else(|| self.lookup_tag_by_name(name)) {
                        out.insert(t);
                    }
                    self.collect_direct_field_tags(sub, dict, out, visited);
                }
                FixLayoutItem::Component { name, .. } => {
                    if visited.insert(name.clone()) {
                        if let Some(comp_items) = dict.components.get(name) {
                            self.collect_direct_field_tags(comp_items, dict, out, visited);
                        }
                        visited.remove(name);
                    }
                }
            }
        }
    }

    pub fn build_group_lookup(&self, msg_type: Option<&str>) -> HashMap<u32, GroupSpec> {
        let mut groups = HashMap::new();

        let has_known_msg = msg_type
            .map(|mt| {
                self.transport_dict.map(|d| d.messages.contains_key(mt)).unwrap_or(false)
                    || self.app_dict.map(|d| d.messages.contains_key(mt)).unwrap_or(false)
            })
            .unwrap_or(false);

        if !has_known_msg {
            // Fallback for unknown/partial messages: collect groups from all components
            if let Some(tr) = self.transport_dict {
                for comp_items in tr.components.values() {
                    self.collect_groups_from_items(comp_items, tr, &mut groups, &mut HashSet::new());
                }
            }
            if let Some(app) = self.app_dict {
                for comp_items in app.components.values() {
                    self.collect_groups_from_items(comp_items, app, &mut groups, &mut HashSet::new());
                }
            }
        }

        // Header, trailer, and specific message layout
        if let Some(tr) = self.transport_dict {
            self.collect_groups_from_items(&tr.header, tr, &mut groups, &mut HashSet::new());
            self.collect_groups_from_items(&tr.trailer, tr, &mut groups, &mut HashSet::new());
        }
        if let Some(mt) = msg_type {
            if let Some(tr) = self.transport_dict {
                if let Some(msg) = tr.messages.get(mt) {
                    self.collect_groups_from_items(&msg.items, tr, &mut groups, &mut HashSet::new());
                }
            }
            if let Some(app) = self.app_dict {
                if let Some(msg) = app.messages.get(mt) {
                    self.collect_groups_from_items(&msg.items, app, &mut groups, &mut HashSet::new());
                }
            }
        }

        // Highest priority: custom repeating groups
        for (tag, spec) in &self.custom_groups {
            groups.insert(*tag, spec.clone());
        }

        groups
    }

    fn collect_groups_from_items(
        &self,
        items: &[FixLayoutItem],
        primary_dict: &FixDictionary,
        out: &mut HashMap<u32, GroupSpec>,
        visited_comps: &mut HashSet<String>,
    ) {
        for item in items {
            match item {
                FixLayoutItem::Field { .. } => {}
                FixLayoutItem::Component { name, .. } => {
                    if visited_comps.insert(name.clone()) {
                        if let Some(comp_items) = primary_dict
                            .components
                            .get(name)
                            .or_else(|| self.app_dict.and_then(|d| d.components.get(name)))
                            .or_else(|| self.transport_dict.and_then(|d| d.components.get(name)))
                        {
                            self.collect_groups_from_items(comp_items, primary_dict, out, visited_comps);
                        }
                        visited_comps.remove(name);
                    }
                }
                FixLayoutItem::Group { name, items: sub, .. } => {
                    if let Some(count_tag) = primary_dict
                        .fields_by_name
                        .get(name)
                        .copied()
                        .or_else(|| self.lookup_tag_by_name(name))
                    {
                        let spec = self.build_group_spec(count_tag, name, sub, primary_dict, visited_comps);
                        // Also register nested groups globally as fallback if needed, and in spec
                        out.insert(count_tag, spec);
                    }
                }
            }
        }
    }

    fn build_group_spec(
        &self,
        count_tag: u32,
        count_name: &str,
        items: &[FixLayoutItem],
        primary_dict: &FixDictionary,
        visited_comps: &mut HashSet<String>,
    ) -> GroupSpec {
        let mut delim_tag: Option<u32> = None;
        let mut member_tags = HashSet::new();
        let mut nested_groups = HashMap::new();

        self.expand_group_members(
            items,
            primary_dict,
            &mut delim_tag,
            &mut member_tags,
            &mut nested_groups,
            visited_comps,
        );

        GroupSpec {
            count_tag,
            count_name: count_name.to_string(),
            delim_tag,
            member_tags,
            nested_groups,
        }
    }

    fn expand_group_members(
        &self,
        items: &[FixLayoutItem],
        primary_dict: &FixDictionary,
        delim_tag: &mut Option<u32>,
        member_tags: &mut HashSet<u32>,
        nested_groups: &mut HashMap<u32, GroupSpec>,
        visited_comps: &mut HashSet<String>,
    ) {
        for item in items {
            match item {
                FixLayoutItem::Field { name, .. } => {
                    if let Some(tag) = primary_dict
                        .fields_by_name
                        .get(name)
                        .copied()
                        .or_else(|| self.lookup_tag_by_name(name))
                    {
                        if delim_tag.is_none() {
                            *delim_tag = Some(tag);
                        }
                        member_tags.insert(tag);
                    }
                }
                FixLayoutItem::Group { name, items: sub, .. } => {
                    if let Some(sub_count_tag) = primary_dict
                        .fields_by_name
                        .get(name)
                        .copied()
                        .or_else(|| self.lookup_tag_by_name(name))
                    {
                        if delim_tag.is_none() {
                            *delim_tag = Some(sub_count_tag);
                        }
                        let sub_spec =
                            self.build_group_spec(sub_count_tag, name, sub, primary_dict, visited_comps);
                        nested_groups.insert(sub_count_tag, sub_spec);
                    }
                }
                FixLayoutItem::Component { name, .. } => {
                    if visited_comps.insert(name.clone()) {
                        if let Some(comp_items) = primary_dict
                            .components
                            .get(name)
                            .or_else(|| self.app_dict.and_then(|d| d.components.get(name)))
                            .or_else(|| self.transport_dict.and_then(|d| d.components.get(name)))
                        {
                            self.expand_group_members(
                                comp_items,
                                primary_dict,
                                delim_tag,
                                member_tags,
                                nested_groups,
                                visited_comps,
                            );
                        }
                        visited_comps.remove(name);
                    }
                }
            }
        }
    }
}
