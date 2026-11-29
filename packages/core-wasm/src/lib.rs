use flexjson_core::fix_dict::{
    CustomFixField, FixDictionary, FixDictionaryRegistry, normalize_fix_version_id,
};
use flexjson_core::types::ParseOptions;
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    value
        .serialize(&Serializer::json_compatible())
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

thread_local! {
    static FIX_REGISTRY: RefCell<FixDictionaryRegistry> = RefCell::new(FixDictionaryRegistry::with_builtins());
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DictionarySummary {
    id: String,
    fix_type: String,
    major: u32,
    minor: u32,
    service_pack: u32,
    source: String,
    field_count: usize,
    message_count: usize,
    component_count: usize,
}

#[wasm_bindgen]
pub fn parse(input: &str) -> Result<JsValue, JsValue> {
    let options = ParseOptions::default();
    let result = FIX_REGISTRY.with(|reg| {
        let r = reg.borrow();
        flexjson_core::parse_with_options(input, &options, &r)
    });
    to_js(&result)
}

#[wasm_bindgen]
pub fn parse_with_options(input: &str, options_json: &str) -> Result<JsValue, JsValue> {
    let options: ParseOptions = if options_json.trim().is_empty() {
        ParseOptions::default()
    } else {
        serde_json::from_str(options_json).map_err(|e| JsValue::from_str(&e.to_string()))?
    };

    let result = FIX_REGISTRY.with(|reg| {
        let r = reg.borrow();
        flexjson_core::parse_with_options(input, &options, &r)
    });
    to_js(&result)
}

#[wasm_bindgen]
pub fn register_fix_dictionary_xml(
    xml: &str,
    override_id: Option<String>,
) -> Result<JsValue, JsValue> {
    let dict = FIX_REGISTRY.with(|reg| {
        let mut r = reg.borrow_mut();
        r.register_xml(xml, override_id.as_deref())
    })
    .map_err(|e| JsValue::from_str(&e))?;

    to_js(&dict)
}

#[wasm_bindgen]
pub fn register_fix_dictionary_json(dict_json: &str) -> Result<(), JsValue> {
    let dict: FixDictionary =
        serde_json::from_str(dict_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    FIX_REGISTRY.with(|reg| {
        reg.borrow_mut().register_dictionary(dict);
    });
    Ok(())
}

#[wasm_bindgen]
pub fn remove_fix_dictionary(id: &str) {
    FIX_REGISTRY.with(|reg| {
        reg.borrow_mut().remove_dictionary(id);
    });
}

#[wasm_bindgen]
pub fn set_custom_fix_fields(custom_fields_json: &str) -> Result<(), JsValue> {
    let fields: Vec<CustomFixField> = if custom_fields_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(custom_fields_json).map_err(|e| JsValue::from_str(&e.to_string()))?
    };
    FIX_REGISTRY.with(|reg| {
        reg.borrow_mut().set_custom_fields(fields);
    });
    Ok(())
}

#[wasm_bindgen]
pub fn export_fix_dictionary_xml(id: &str) -> Result<String, JsValue> {
    FIX_REGISTRY.with(|reg| reg.borrow().export_dictionary_xml(id))
        .map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen]
pub fn get_fix_dictionaries_summary() -> Result<JsValue, JsValue> {
    let mut list: Vec<DictionarySummary> = FIX_REGISTRY.with(|reg| {
        let r = reg.borrow();
        r.dictionaries
            .values()
            .map(|d| {
                let mut merged = d.clone();
                merged.apply_custom_fields(&r.custom_fields);
                DictionarySummary {
                    id: merged.id,
                    fix_type: merged.fix_type,
                    major: merged.major,
                    minor: merged.minor,
                    service_pack: merged.service_pack,
                    source: merged.source,
                    field_count: merged.fields_by_tag.len(),
                    message_count: merged.messages.len(),
                    component_count: merged.components.len(),
                }
            })
            .collect()
    });
    list.sort_by(|a, b| a.id.cmp(&b.id));
    to_js(&list)
}

#[wasm_bindgen]
pub fn get_fix_dictionary_details(id: &str) -> Result<JsValue, JsValue> {
    let key = normalize_fix_version_id(id);
    let dict = FIX_REGISTRY.with(|reg| {
        let r = reg.borrow();
        r.dictionaries.get(&key).cloned().map(|mut d| {
            d.apply_custom_fields(&r.custom_fields);
            d
        })
    });
    match dict {
        Some(d) => to_js(&d),
        None => Err(JsValue::from_str(&format!("Dictionary '{}' not found", id))),
    }
}
