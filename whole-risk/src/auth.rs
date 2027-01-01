use crate::session::{
    clear_cookie_header, cookie_secure, read_cookie, session_cookie_header, session_from_headers,
    set_cookie_header, OAUTH_COOKIE,
};
use crate::types::SessionData;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Form;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const ISSUER: &str = "https://auth.openai.com";
const AUTHORIZATION_ENDPOINT: &str = "https://auth.openai.com/api/accounts/authorize";
const TOKEN_ENDPOINT: &str = "https://auth.openai.com/api/accounts/oauth/token";
const IDENTITY_SCOPES: &str = "openid profile email";
const PLAN_SCOPES: &str =
    "openid profile email chatgpt.tokens.use.direct offline_access resource.invoke";

#[derive(Clone)]
pub struct AppState {
    pub leptos_options: leptos::prelude::LeptosOptions,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct OauthTransaction {
    state: String,
    nonce: String,
    code_verifier: String,
    plan_usage: bool,
}

#[derive(Deserialize)]
pub struct ConsentForm {
    pub plan_usage: String,
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub fn oauth_configured() -> bool {
    env_nonempty("OPENAI_CLIENT_ID").is_some() && env_nonempty("OPENAI_REDIRECT_URI").is_some()
}

fn env_nonempty(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn pkce_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn encode_oauth(tx: &OauthTransaction) -> String {
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(tx).expect("oauth json"));
    let signed = crate::session::encode_session(&SessionData {
        display_name: Some(payload.clone()),
        ..SessionData::default()
    });
    let signature = signed.split_once('.').map(|(_, sig)| sig).unwrap_or("");
    format!("{payload}.{signature}")
}

fn decode_oauth(value: &str) -> Option<OauthTransaction> {
    let (payload, signature) = value.split_once('.')?;
    let expected = crate::session::encode_session(&SessionData {
        display_name: Some(payload.to_string()),
        ..SessionData::default()
    });
    let expected_sig = expected.split_once('.').map(|(_, sig)| sig)?;
    if expected_sig != signature {
        return None;
    }
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub async fn start_sign_in(headers: HeaderMap, Form(form): Form<ConsentForm>) -> Response {
    let plan_usage = form.plan_usage == "true";
    if !oauth_configured() {
        let mut session = session_from_headers(&headers);
        if !session.mocked_auth {
            session = SessionData::default();
        }
        session.signed_in = true;
        session.mocked_auth = true;
        session.plan_usage = Some(plan_usage);
        session.display_name = Some("Prototype user".into());
        session.email = Some("you@example.com".into());
        session.subject = Some("mock-user".into());
        return (
            [(header::SET_COOKIE, session_cookie_header(&session))],
            Redirect::to("/chat"),
        )
            .into_response();
    }

    let tx = OauthTransaction {
        state: random_token(),
        nonce: random_token(),
        code_verifier: random_token(),
        plan_usage,
    };
    let client_id = env_nonempty("OPENAI_CLIENT_ID").unwrap();
    let redirect_uri = env_nonempty("OPENAI_REDIRECT_URI").unwrap();
    let scopes = if plan_usage {
        PLAN_SCOPES
    } else {
        IDENTITY_SCOPES
    };
    let url = format!(
        "{AUTHORIZATION_ENDPOINT}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&nonce={}&code_challenge={}&code_challenge_method=S256",
        urlencoding::encode(&client_id),
        urlencoding::encode(&redirect_uri),
        urlencoding::encode(scopes),
        urlencoding::encode(&tx.state),
        urlencoding::encode(&tx.nonce),
        urlencoding::encode(&pkce_challenge(&tx.code_verifier)),
    );

    (
        [(
            header::SET_COOKIE,
            set_cookie_header(OAUTH_COOKIE, &encode_oauth(&tx), 600),
        )],
        Redirect::to(&url),
    )
        .into_response()
}

pub async fn callback(headers: HeaderMap, Query(query): Query<CallbackQuery>) -> Response {
    if query.error.is_some() {
        return Redirect::to("/signin?error=oauth").into_response();
    }
    let Some(code) = query.code else {
        return Redirect::to("/signin?error=oauth").into_response();
    };
    let Some(returned_state) = query.state else {
        return Redirect::to("/signin?error=oauth").into_response();
    };
    let Some(tx) = read_cookie(&headers, OAUTH_COOKIE).and_then(|value| decode_oauth(&value))
    else {
        return Redirect::to("/signin?error=oauth").into_response();
    };
    if tx.state != returned_state {
        return Redirect::to("/signin?error=oauth").into_response();
    }

    match exchange_code(&code, &tx).await {
        Ok(identity) => {
            let mut session = session_from_headers(&headers);
            if session.mocked_auth
                || identity.subject.is_none()
                || session.subject != identity.subject
            {
                session = SessionData::default();
            }
            session.signed_in = true;
            session.mocked_auth = false;
            session.plan_usage = Some(tx.plan_usage);
            session.display_name = identity.name;
            session.email = identity.email;
            session.subject = identity.subject;
            let mut response = Redirect::to("/chat").into_response();
            response
                .headers_mut()
                .append(header::SET_COOKIE, session_cookie_header(&session));
            response
                .headers_mut()
                .append(header::SET_COOKIE, clear_cookie_header(OAUTH_COOKIE));
            response
        }
        Err(_) => Redirect::to("/signin?error=oauth").into_response(),
    }
}

struct Identity {
    subject: Option<String>,
    name: Option<String>,
    email: Option<String>,
}

async fn exchange_code(code: &str, tx: &OauthTransaction) -> Result<Identity, String> {
    let client_id = env_nonempty("OPENAI_CLIENT_ID").ok_or("missing client id")?;
    let redirect_uri = env_nonempty("OPENAI_REDIRECT_URI").ok_or("missing redirect")?;
    let mut params = vec![
        ("grant_type", "authorization_code".to_string()),
        ("code", code.to_string()),
        ("redirect_uri", redirect_uri),
        ("client_id", client_id.clone()),
        ("code_verifier", tx.code_verifier.clone()),
    ];
    if let Some(secret) = env_nonempty("OPENAI_CLIENT_SECRET") {
        params.push(("client_secret", secret));
    }

    let client = reqwest::Client::new();
    let token_response = client
        .post(TOKEN_ENDPOINT)
        .form(&params)
        .send()
        .await
        .map_err(|err| err.to_string())?;
    if !token_response.status().is_success() {
        return Err("token exchange failed".into());
    }
    let body: serde_json::Value = token_response.json().await.map_err(|err| err.to_string())?;
    let id_token = body
        .get("id_token")
        .and_then(|value| value.as_str())
        .ok_or("missing id token")?;
    parse_id_token(id_token, &client_id, &tx.nonce)
}

fn parse_id_token(id_token: &str, client_id: &str, nonce: &str) -> Result<Identity, String> {
    let payload = id_token.split('.').nth(1).ok_or("malformed id token")?;
    let bytes = URL_SAFE_NO_PAD
        .decode(payload)
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(payload))
        .map_err(|err| err.to_string())?;
    let claims: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|err| err.to_string())?;
    if claims.get("iss").and_then(|value| value.as_str()) != Some(ISSUER) {
        return Err("issuer mismatch".into());
    }
    let audience_ok = match claims.get("aud") {
        Some(serde_json::Value::String(aud)) => aud == client_id,
        Some(serde_json::Value::Array(values)) => {
            values.iter().any(|value| value.as_str() == Some(client_id))
        }
        _ => false,
    };
    if !audience_ok {
        return Err("audience mismatch".into());
    }
    if claims.get("nonce").and_then(|value| value.as_str()) != Some(nonce) {
        return Err("nonce mismatch".into());
    }
    Ok(Identity {
        subject: claims
            .get("sub")
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned),
        name: claims
            .get("name")
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned),
        email: claims
            .get("email")
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned),
    })
}

pub async fn logout() -> Response {
    (
        [(
            header::SET_COOKIE,
            clear_cookie_header(crate::session::SESSION_COOKIE),
        )],
        Redirect::to("/"),
    )
        .into_response()
}

pub async fn save_session(
    headers: HeaderMap,
    axum::Json(data): axum::Json<SessionData>,
) -> Response {
    let current = session_from_headers(&headers);
    if !current.signed_in {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if !data.profile.valid() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let mut next = data;
    next.signed_in = true;
    next.mocked_auth = current.mocked_auth;
    next.plan_usage = current.plan_usage;
    next.display_name = current.display_name;
    next.email = current.email;
    next.subject = current.subject;
    (
        [(header::SET_COOKIE, session_cookie_header(&next))],
        StatusCode::NO_CONTENT,
    )
        .into_response()
}

pub async fn load_session(headers: HeaderMap) -> impl IntoResponse {
    axum::Json(session_from_headers(&headers))
}

pub async fn auth_config() -> impl IntoResponse {
    axum::Json(serde_json::json!({
        "oauth_configured": oauth_configured(),
        "cookie_secure": cookie_secure(),
    }))
}

pub async fn health() -> impl IntoResponse {
    "ok"
}

#[allow(dead_code)]
pub fn leptos_state(options: leptos::prelude::LeptosOptions) -> AppState {
    AppState {
        leptos_options: options,
    }
}

// Keep State in scope for the router wiring in main.rs.
#[allow(dead_code)]
fn _state_marker(_: State<AppState>) {}
