use crate::types::SessionData;
use axum::http::{header, HeaderMap, HeaderValue};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE: &str = "breakwater_session";
pub const OAUTH_COOKIE: &str = "breakwater_oauth";

pub fn session_secret() -> Vec<u8> {
    std::env::var("SESSION_SECRET")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "breakwater-dev-session-secret".into())
        .into_bytes()
}

pub fn cookie_secure() -> bool {
    std::env::var("COOKIE_SECURE")
        .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        .unwrap_or_else(|_| std::env::var("RENDER").is_ok())
}

fn sign(payload: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(&session_secret()).expect("HMAC key");
    mac.update(payload.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn encode_session(data: &SessionData) -> String {
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(data).expect("session json"));
    format!("{payload}.{}", sign(&payload))
}

pub fn decode_session(value: &str) -> Option<SessionData> {
    let (payload, signature) = value.split_once('.')?;
    if sign(payload) != signature {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn read_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let cookie = headers.get(header::COOKIE)?.to_str().ok()?;
    cookie.split(';').find_map(|part| {
        let part = part.trim();
        part.strip_prefix(&format!("{name}="))
            .map(|value| value.to_string())
    })
}

pub fn session_from_headers(headers: &HeaderMap) -> SessionData {
    read_cookie(headers, SESSION_COOKIE)
        .and_then(|value| decode_session(&value))
        .unwrap_or_default()
}

pub fn set_cookie_header(name: &str, value: &str, max_age: i64) -> HeaderValue {
    let secure = if cookie_secure() { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    ))
    .expect("cookie header")
}

pub fn clear_cookie_header(name: &str) -> HeaderValue {
    set_cookie_header(name, "", 0)
}

pub fn session_cookie_header(data: &SessionData) -> HeaderValue {
    set_cookie_header(SESSION_COOKIE, &encode_session(data), 60 * 60 * 24 * 14)
}
