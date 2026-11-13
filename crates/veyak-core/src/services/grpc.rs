use crate::state::AppState;
use std::collections::BTreeMap;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;
use veyak_error::AppResult;
use veyak_grpc::client::{
    descriptor_pool_to_services, find_method_descriptor, invoke_unary, start_grpc_stream,
    StreamEvent,
};
use veyak_grpc::manager::GrpcActiveStream;
use veyak_models::{GrpcRequest, GrpcResponse, GrpcService, GrpcStreamEvent};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum GrpcStreamNotification {
    Message(GrpcStreamEvent),
    Metadata {
        connection_id: String,
        metadata: BTreeMap<String, String>,
    },
    Status {
        connection_id: String,
        status: String,
        error: Option<String>,
        status_code: Option<i32>,
        status_text: Option<String>,
        metadata: Option<BTreeMap<String, String>>,
    },
}

pub async fn grpc_reflect(
    state: &AppState,
    address: &str,
) -> AppResult<Vec<GrpcService>> {
    let settings = crate::db::settings::get_settings(&state.data_dir)?;
    let services = state
        .grpc_state
        .reflect_and_cache(address, settings.verify_ssl_certificates)
        .await?;
    Ok(services)
}

pub async fn grpc_parse_proto(
    state: &AppState,
    files: &[String],
    include_dirs: &[String],
) -> AppResult<Vec<GrpcService>> {
    let pool = state
        .grpc_state
        .get_or_compile_proto(files, include_dirs)
        .await?;
    Ok(descriptor_pool_to_services(&pool))
}

pub async fn grpc_invoke(
    state: &AppState,
    request: GrpcRequest,
    event_tx: Option<mpsc::UnboundedSender<GrpcStreamNotification>>,
) -> AppResult<GrpcResponse> {
    let settings = crate::db::settings::get_settings(&state.data_dir)?;
    let validate_certificates = settings.verify_ssl_certificates;
    let start = Instant::now();

    let pool = if request.use_reflection || request.proto_file_ids.is_empty() {
        state
            .grpc_state
            .get_or_reflect_pool(&request.url, validate_certificates, &request.service)
            .await?
    } else {
        state
            .grpc_state
            .get_or_compile_proto(&request.proto_file_ids, &[])
            .await?
    };

    let method_desc = find_method_descriptor(&pool, &request.service, &request.method)?;

    let mut metadata = BTreeMap::new();
    for row in request.metadata {
        if row.enabled {
            metadata.insert(row.key, row.value);
        }
    }

    let is_streaming = method_desc.is_server_streaming() || method_desc.is_client_streaming();

    if is_streaming {
        let connection_id = Uuid::new_v4().to_string();
        let cancel_token = CancellationToken::new();

        let stream_handle = start_grpc_stream(
            cancel_token.clone(),
            &request.url,
            validate_certificates,
            method_desc.clone(),
            metadata,
            &request.message,
        )
        .await?;

        let active_stream = GrpcActiveStream {
            connection_id: connection_id.clone(),
            cancel_token,
            outbound_tx: stream_handle.outbound_tx,
            input_descriptor: method_desc.input(),
        };

        state.grpc_state.stream_manager.insert(active_stream).await;

        let cid = connection_id.clone();
        let stream_manager = state.grpc_state.stream_manager.clone();
        let mut rx = stream_handle.rx;

        tokio::spawn(async move {
            while let Some(event) = rx.recv().await {
                let timestamp = chrono::Utc::now().to_rfc3339();
                match event {
                    StreamEvent::Message(data) => {
                        if let Some(ref tx) = event_tx {
                            let _ = tx.send(GrpcStreamNotification::Message(GrpcStreamEvent {
                                connection_id: cid.clone(),
                                direction: "received".to_string(),
                                message: data,
                                timestamp,
                            }));
                        }
                    }
                    StreamEvent::Metadata(meta) => {
                        if let Some(ref tx) = event_tx {
                            let _ = tx.send(GrpcStreamNotification::Metadata {
                                connection_id: cid.clone(),
                                metadata: meta,
                            });
                        }
                    }
                    StreamEvent::Error {
                        message,
                        code,
                        status_text,
                        metadata,
                    } => {
                        if let Some(ref tx) = event_tx {
                            let _ = tx.send(GrpcStreamNotification::Message(GrpcStreamEvent {
                                connection_id: cid.clone(),
                                direction: "received".to_string(),
                                message: format!("{}: {}", status_text, message),
                                timestamp: timestamp.clone(),
                            }));
                            let _ = tx.send(GrpcStreamNotification::Status {
                                connection_id: cid.clone(),
                                status: "error".to_string(),
                                error: Some(message),
                                status_code: Some(code as i32),
                                status_text: Some(status_text),
                                metadata: Some(metadata),
                            });
                        }
                    }
                    StreamEvent::Closed { metadata } => {
                        if let Some(ref tx) = event_tx {
                            let _ = tx.send(GrpcStreamNotification::Status {
                                connection_id: cid.clone(),
                                status: "closed".to_string(),
                                error: None,
                                status_code: None,
                                status_text: None,
                                metadata: Some(metadata),
                            });
                        }
                    }
                }
            }
            let _ = stream_manager.remove(&cid).await;
        });

        let duration_ms = start.elapsed().as_millis();
        let mut resp_metadata = BTreeMap::new();
        resp_metadata.insert("x-veyak-connection-id".to_string(), connection_id);

        Ok(GrpcResponse {
            status: 0,
            status_text: "Streaming".to_string(),
            time_ms: duration_ms,
            size_bytes: 0,
            metadata: resp_metadata,
            message: "Stream established".to_string(),
        })
    } else {
        let unary_res = invoke_unary(
            &request.url,
            validate_certificates,
            method_desc,
            metadata,
            &request.message,
        )
        .await?;

        let duration_ms = start.elapsed().as_millis();

        Ok(GrpcResponse {
            status: unary_res.status,
            status_text: unary_res.status_text,
            time_ms: duration_ms,
            size_bytes: unary_res.message.len() as u64,
            metadata: unary_res.metadata,
            message: unary_res.message,
        })
    }
}

pub async fn grpc_send_message(
    state: &AppState,
    connection_id: &str,
    message: &str,
) -> AppResult<GrpcStreamEvent> {
    state
        .grpc_state
        .stream_manager
        .send_message(connection_id, message)
        .await
        .map_err(|e| veyak_error::AppError::GrpcError(e))?;

    let timestamp = chrono::Utc::now().to_rfc3339();
    Ok(GrpcStreamEvent {
        connection_id: connection_id.to_string(),
        direction: "sent".to_string(),
        message: message.to_string(),
        timestamp,
    })
}

pub async fn grpc_cancel(
    state: &AppState,
    connection_id: &str,
) -> AppResult<bool> {
    Ok(state.grpc_state.stream_manager.cancel(connection_id).await)
}
