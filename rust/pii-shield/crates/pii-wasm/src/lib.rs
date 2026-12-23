//! Thin wasm-bindgen wrapper around `pii-core`. All logic lives in the core.
//!
//! Offsets returned to JavaScript are UTF-16 code-unit indices, so they can
//! be used directly with `String.prototype.slice`.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Array, Object, Reflect};
use pii_core::{Config, PiiType};
use wasm_bindgen::prelude::*;

fn set(obj: &Object, key: &str, val: impl Into<JsValue>) {
    let _ = Reflect::set(obj, &JsValue::from_str(key), &val.into());
}

/// Build a `Config` from `{ types?: string[], upiKnownHandlesOnly?: boolean }`.
fn config_from(options: &JsValue) -> Result<Config, JsError> {
    let mut cfg = Config::default();
    if options.is_undefined() || options.is_null() {
        return Ok(cfg);
    }
    let types = Reflect::get(options, &"types".into()).unwrap_or(JsValue::UNDEFINED);
    if !types.is_undefined() {
        let mut kinds = Vec::new();
        for t in Array::from(&types).iter() {
            let name = t.as_string().unwrap_or_default();
            kinds.push(
                PiiType::from_label(&name)
                    .ok_or_else(|| JsError::new(&format!("unknown PII type: {name}")))?,
            );
        }
        cfg = Config::only(&kinds);
    }
    let strict = Reflect::get(options, &"upiKnownHandlesOnly".into()).unwrap_or(JsValue::UNDEFINED);
    if let Some(b) = strict.as_bool() {
        cfg.upi_known_handles_only = b;
    }
    Ok(cfg)
}

/// Converts ascending byte offsets in `text` to UTF-16 offsets in one pass.
struct Utf16Cursor<'a> {
    text: &'a str,
    byte: usize,
    utf16: usize,
}

impl<'a> Utf16Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Utf16Cursor {
            text,
            byte: 0,
            utf16: 0,
        }
    }
    fn to(&mut self, byte: usize) -> usize {
        let seg = &self.text[self.byte..byte];
        self.utf16 += if seg.is_ascii() {
            seg.len()
        } else {
            seg.encode_utf16().count()
        };
        self.byte = byte;
        self.utf16
    }
}

/// Build the entity array as one JSON string and parse it on the JS side.
/// One boundary crossing instead of ~5 per entity: about 3x faster than
/// creating each object with `Reflect.set` when there are thousands.
fn matches_to_js(
    text: &str,
    items: impl Iterator<Item = (PiiType, usize, usize, Option<String>)>,
) -> Array {
    use std::fmt::Write;
    let mut json = String::from("[");
    let mut cur = Utf16Cursor::new(text);
    for (i, (kind, start, end, placeholder)) in items.enumerate() {
        if i > 0 {
            json.push(',');
        }
        // Labels and placeholders are plain ASCII: no escaping needed.
        let _ = write!(
            json,
            r#"{{"type":"{}","start":{},"end":{}"#,
            kind.label(),
            cur.to(start),
            cur.to(end)
        );
        if let Some(p) = placeholder {
            let _ = write!(json, r#","placeholder":"{p}""#);
        }
        json.push('}');
    }
    json.push(']');
    js_sys::JSON::parse(&json)
        .map(|v| Array::from(&v))
        .unwrap_or_default()
}

/// Compile the regexes now instead of on the first call (~ms).
#[wasm_bindgen(js_name = warmUp)]
pub fn warm_up() {
    pii_core::warm_up();
}

/// Detect PII without a session: `[{ type, start, end }]`.
#[wasm_bindgen]
pub fn detect(text: &str, options: JsValue) -> Result<Array, JsError> {
    let cfg = config_from(&options)?;
    let m = pii_core::detect(text, &cfg);
    Ok(matches_to_js(
        text,
        m.into_iter().map(|m| (m.kind, m.start, m.end, None)),
    ))
}

/// A redaction session. Keeps the placeholder ↔ value map in WASM memory;
/// call `free()` (or let it be garbage-collected) to zero it.
#[wasm_bindgen]
pub struct Session {
    inner: Rc<RefCell<pii_core::Session>>,
}

#[wasm_bindgen]
impl Session {
    #[wasm_bindgen(constructor)]
    pub fn new(options: JsValue) -> Result<Session, JsError> {
        Ok(Session {
            inner: Rc::new(RefCell::new(pii_core::Session::with_config(config_from(
                &options,
            )?))),
        })
    }

    /// `{ text, entities: [{ type, start, end, placeholder }] }`
    pub fn redact(&self, text: &str) -> Object {
        let r = self.inner.borrow_mut().redact(text);
        let out = Object::new();
        let entities = matches_to_js(
            text,
            r.entities
                .into_iter()
                .map(|e| (e.kind, e.start, e.end, Some(e.placeholder))),
        );
        set(&out, "text", r.text);
        set(&out, "entities", entities);
        out
    }

    /// Redact and return only the text (no per-entity objects): the fast path.
    #[wasm_bindgen(js_name = redactText)]
    pub fn redact_text(&self, text: &str) -> String {
        self.inner.borrow_mut().redact(text).text
    }

    /// Put real values back; tolerant of `CARD_1`, `[card_1]`, `[CARD 1]`.
    pub fn restore(&self, text: &str) -> String {
        self.inner.borrow().restore(text)
    }

    /// Real value for one placeholder, or `undefined`.
    pub fn lookup(&self, placeholder: &str) -> Option<String> {
        self.inner.borrow().lookup(placeholder).map(str::to_owned)
    }

    /// Number of distinct values held.
    #[wasm_bindgen(getter)]
    pub fn size(&self) -> u32 {
        self.inner.borrow().len() as u32
    }

    /// Zero and forget the mapping.
    pub fn clear(&self) {
        self.inner.borrow_mut().clear();
    }

    /// A restorer for a streamed response. Feed chunks with `push`, then call `finish`.
    #[wasm_bindgen(js_name = streamRestorer)]
    pub fn stream_restorer(&self) -> StreamRestorer {
        StreamRestorer {
            session: self.inner.clone(),
            inner: pii_core::StreamRestorer::default(),
        }
    }
}

#[wasm_bindgen]
pub struct StreamRestorer {
    session: Rc<RefCell<pii_core::Session>>,
    inner: pii_core::StreamRestorer,
}

#[wasm_bindgen]
impl StreamRestorer {
    /// Returns the text that is safe to show now (may be empty).
    pub fn push(&mut self, chunk: &str) -> String {
        self.inner.push(&self.session.borrow(), chunk)
    }

    /// Flush the held-back tail at the end of the stream.
    pub fn finish(&mut self) -> String {
        self.inner.finish(&self.session.borrow())
    }
}
