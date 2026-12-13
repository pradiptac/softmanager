//! Instant helpers: ISO-8601 writes, millis-or-ISO reads.

use licensing_core::parse_instant_ms;

pub fn now_ms() -> i64 {
    worker::Date::now().as_millis() as i64
}

pub fn now_iso() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_else(|| format!("{}", now_ms()))
}

pub fn parse_ms(raw: &str) -> Option<i64> {
    parse_instant_ms(raw)
}

pub fn add_days_iso(from_iso_or_ms: &str, days: i64) -> String {
    add_ms_iso(from_iso_or_ms, days.saturating_mul(24 * 60 * 60 * 1000))
}

pub fn add_ms_iso(from_iso_or_ms: &str, delta_ms: i64) -> String {
    let base = parse_ms(from_iso_or_ms).unwrap_or_else(now_ms);
    ms_to_iso(base.saturating_add(delta_ms))
}

pub fn ms_to_iso(ms: i64) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    d.to_iso_string()
        .as_string()
        .unwrap_or_else(|| format!("{ms}"))
}
