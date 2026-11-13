use std::sync::Arc;

use futures_util::{SinkExt, StreamExt};
use rustls::ClientConfig;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{connect_async_tls_with_config, Connector};

use crate::db;
use crate::state::AppState;
use veyak_error::{AppError, AppResult};
use veyak_models::{AppSettings, WsEvent, WsSavedMessage};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{Error, SignatureScheme};

#[derive(Debug)]
struct NoCertificateVerification;

impl ServerCertVerifier for NoCertificateVerification {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        rustls::crypto::aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn build_ws_client(setting: &AppSettings) -> AppResult<Connector> {
    let mut config = ClientConfig::builder()
        .with_root_certificates(rustls::RootCertStore::empty())
        .with_no_client_auth();

    if !setting.verify_ssl_certificates {
        config
            .dangerous()
            .set_certificate_verifier(Arc::new(NoCertificateVerification));
    };

    let connector = Connector::Rustls(Arc::new(config));
    Ok(connector)
}

fn check_is_secure_ws(url: &str) -> bool {
    url.starts_with("wss")
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WsStatusUpdate {
    pub connection_id: String,
    pub status: String,
}

pub async fn ws_connect(
    state: &AppState,
    url: String,
    headers: Vec<(String, String)>,
    event_tx: mpsc::UnboundedSender<WsEvent>,
    status_tx: Option<mpsc::UnboundedSender<WsStatusUpdate>>,
) -> AppResult<String> {
    let dd = &state.data_dir;
    let settings = db::settings::get_settings(dd)?;
    let mut request = url
        .clone()
        .into_client_request()
        .map_err(|e| AppError::WebSocket(format!("invalid websocket URL: {e}")))?;

    for (key, value) in &headers {
        let header_name = key
            .parse::<http::header::HeaderName>()
            .map_err(|e| AppError::WebSocket(format!("invalid header name '{key}': {e}")))?;
        let header_value = value
            .parse::<http::header::HeaderValue>()
            .map_err(|e| AppError::WebSocket(format!("invalid header value for '{key}': {e}")))?;
        request.headers_mut().insert(header_name, header_value);
    }

    let connector = build_ws_client(&settings)?;
    let (ws_stream, _response) = if check_is_secure_ws(&url) {
        connect_async_tls_with_config(
            request,
            None,
            false,
            Some(connector),
        )
        .await
        .map_err(|e| AppError::WebSocket(format!("TLS connection failed: {e}")))?
    } else {
        tokio_tungstenite::connect_async(request)
            .await
            .map_err(|e| AppError::WebSocket(format!("connection failed: {e}")))?
    };

    let (mut write, mut read) = ws_stream.split();
    let connection_id = veyak_db::new_id();
    let cid = connection_id.clone();

    let (tx, mut rx) = mpsc::unbounded_channel();
    state
        .ws_connections
        .lock()
        .await
        .insert(connection_id.clone(), tx);

    let connections = state.ws_connections.clone();
    let cid_for_task = cid.clone();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                Some(msg) = rx.recv() => {
                    if write.send(msg).await.is_err() {
                        break;
                    }
                }
                frame = read.next() => {
                    match frame {
                        Some(Ok(msg)) => {
                            if msg.is_close() {
                                let _ = event_tx.send(WsEvent {
                                    connection_id: cid_for_task.clone(),
                                    direction: "closed".to_string(),
                                    data: String::new(),
                                    timestamp: veyak_db::now_iso(),
                                });
                                break;
                            }
                            if msg.is_text() || msg.is_binary() {
                                let data = msg.to_text()
                                    .map(|s| s.to_string())
                                    .unwrap_or_else(|_| format!("<binary {} bytes>", msg.len()));
                                let _ = event_tx.send(WsEvent {
                                    connection_id: cid_for_task.clone(),
                                    direction: "received".to_string(),
                                    data,
                                    timestamp: veyak_db::now_iso(),
                                });
                            }
                        }
                        Some(Err(_)) | None => break,
                    }
                }
            }
        }

        connections.lock().await.remove(&cid_for_task);

        if let Some(status_tx) = status_tx {
            let _ = status_tx.send(WsStatusUpdate {
                connection_id: cid_for_task,
                status: "disconnected".to_string(),
            });
        }
    });

    Ok(cid)
}

pub async fn ws_send(
    state: &AppState,
    connection_id: &str,
    message: &str,
) -> AppResult<WsEvent> {
    let connections = state.ws_connections.lock().await;
    let tx = connections
        .get(connection_id)
        .ok_or_else(|| AppError::WebSocket("connection not found (may have been closed)".into()))?;

    tx.send(tokio_tungstenite::tungstenite::Message::Text(
        message.to_string().into(),
    ))
    .map_err(|e| AppError::WebSocket(format!("failed to send: {e}")))?;

    Ok(WsEvent {
        connection_id: connection_id.to_string(),
        direction: "sent".to_string(),
        data: message.to_string(),
        timestamp: veyak_db::now_iso(),
    })
}

pub async fn ws_disconnect(state: &AppState, connection_id: &str) -> AppResult<()> {
    let mut connections = state.ws_connections.lock().await;
    if let Some(tx) = connections.remove(connection_id) {
        let _ = tx.send(tokio_tungstenite::tungstenite::Message::Close(None));
    }
    Ok(())
}

pub fn ws_list_saved_messages(
    state: &AppState,
    request_id: &str,
) -> AppResult<Vec<WsSavedMessage>> {
    db::ws_messages::list_saved_messages(&state.data_dir, request_id)
}

pub fn ws_add_saved_message(
    state: &AppState,
    request_id: &str,
    name: &str,
    data: &str,
) -> AppResult<WsSavedMessage> {
    db::ws_messages::add_saved_message(&state.data_dir, request_id, name, data)
}

pub fn ws_update_saved_message(
    state: &AppState,
    request_id: &str,
    message: &WsSavedMessage,
) -> AppResult<()> {
    db::ws_messages::update_saved_message(&state.data_dir, request_id, message)
}

pub fn ws_delete_saved_message(
    state: &AppState,
    request_id: &str,
    message_id: &str,
) -> AppResult<()> {
    db::ws_messages::delete_saved_message(&state.data_dir, request_id, message_id)
}
