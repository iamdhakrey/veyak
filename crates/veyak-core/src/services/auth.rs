use std::sync::Arc;
use tokio::sync::Mutex;
use veyak_error::{AppError, AppResult};
use veyak_models::{AuthState, PkceSession, User};

use veyak_auth as auth_core;

/// Shared in-memory PKCE session for the in-flight login attempt.
pub type PkceSessionState = Arc<Mutex<Option<PkceSession>>>;

pub fn new_pkce_session_state() -> PkceSessionState {
    Arc::new(Mutex::new(None))
}

pub async fn get_current_user() -> AppResult<Option<User>> {
    let auth_state = auth_core::load_auth_state()?;
    match (&auth_state.user, &auth_state.tokens) {
        (Some(user), Some(tokens)) if auth_core::is_token_valid(tokens) => Ok(Some(user.clone())),
        (_, Some(tokens)) if auth_core::is_token_valid(tokens) => {
            match auth_core::fetch_user_info(&tokens.access_token).await {
                Ok(user) => {
                    let new_state = AuthState {
                        user: Some(user.clone()),
                        tokens: Some(tokens.clone()),
                    };
                    auth_core::save_auth_state(&new_state)?;
                    Ok(Some(user))
                }
                Err(_) => Ok(None),
            }
        }
        _ => Ok(None),
    }
}

pub async fn get_access_token() -> AppResult<Option<String>> {
    let auth_state = auth_core::load_auth_state()?;
    match auth_state.tokens {
        Some(tokens) if auth_core::is_token_valid(&tokens) => Ok(Some(tokens.access_token)),
        _ => Ok(None),
    }
}

pub async fn is_authenticated() -> AppResult<bool> {
    let auth_state = auth_core::load_auth_state()?;
    match auth_state.tokens {
        Some(tokens) => Ok(auth_core::is_token_valid(&tokens)),
        None => Ok(false),
    }
}

pub async fn get_auth_state() -> AppResult<AuthState> {
    auth_core::load_auth_state()
}

pub async fn auth_start_login(
    pkce_state: &PkceSessionState,
    loopback_uri: &str,
) -> AppResult<String> {
    let verifier = auth_core::generate_random_string(64);
    let pkce_state_param = auth_core::generate_random_string(32);
    let challenge = auth_core::generate_code_challenge(&verifier);

    let session = PkceSession {
        state: pkce_state_param.clone(),
        code_verifier: verifier,
        loopback_uri: loopback_uri.to_string(),
    };

    *pkce_state.lock().await = Some(session);

    let authorize_url = auth_core::build_authorize_url(&challenge, &pkce_state_param, loopback_uri);
    Ok(authorize_url)
}

pub async fn auth_handle_callback(
    pkce_state: &PkceSessionState,
    callback_url: &str,
) -> AppResult<AuthState> {
    let parsed = url::Url::parse(callback_url)
        .map_err(|e| AppError::Invalid(format!("invalid callback URL: {e}")))?;

    if let Some(error) = parsed.query_pairs().find(|(k, _)| k == "error") {
        let desc = parsed
            .query_pairs()
            .find(|(k, _)| k == "error_description")
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| error.1.to_string());
        return Err(AppError::Http(format!("authentication failed: {desc}")));
    }

    let code = parsed
        .query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.to_string())
        .ok_or_else(|| AppError::Invalid("missing 'code' in callback".into()))?;

    let returned_state = parsed
        .query_pairs()
        .find(|(k, _)| k == "state")
        .map(|(_, v)| v.to_string())
        .ok_or_else(|| AppError::Invalid("missing 'state' in callback".into()))?;

    let session = pkce_state
        .lock()
        .await
        .take()
        .ok_or_else(|| AppError::Invalid("no pending login session".into()))?;

    if session.state != returned_state {
        return Err(AppError::Invalid("state mismatch — possible CSRF".into()));
    }

    let tokens =
        auth_core::exchange_code_for_tokens(&code, &session.code_verifier, &session.loopback_uri)
            .await?;

    let user = auth_core::fetch_user_info(&tokens.access_token).await?;

    let auth_state = AuthState {
        user: Some(user),
        tokens: Some(tokens),
    };
    auth_core::save_auth_state(&auth_state)?;

    Ok(auth_state)
}

pub async fn auth_logout() -> AppResult<String> {
    let auth_state = auth_core::load_auth_state()?;

    if let Some(tokens) = &auth_state.tokens {
        let _ = auth_core::revoke_token(&tokens.access_token).await;
    }

    auth_core::clear_auth_state()?;

    let logout_url = format!(
        "https://{}/v2/logout?client_id={}&returnTo={}",
        auth_core::AUTH0_DOMAIN,
        auth_core::CLIENT_ID,
        urlencoding::encode(auth_core::REDIRECT_URI),
    );
    Ok(logout_url)
}
