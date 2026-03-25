use axum::{Json, http::HeaderMap};
use crate::models::ingest::{IngestRequest, IngestResponse};
use crate::db::mongo::insert_batch;
use serde_json::{json, Value};

pub async fn ingest(
    headers: HeaderMap,
    Json(payload): Json<IngestRequest>,
) -> Json<IngestResponse> {

    let user = headers.get("Melo_user")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let pwd = headers.get("Melo_pwd")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let db = headers.get("Melo_db")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let enriched: Vec<Value> = payload.batch.into_iter().map(|mut item| {
        if let Value::Object(ref mut map) = item {
            map.insert("session_id".to_string(), json!(payload.session_id.clone()));
            map.insert("platform".to_string(), json!(payload.platform.clone()));
            map.insert("runtime".to_string(), json!(payload.runtime.clone()));
        }
        item
    }).collect();

    let count = insert_batch(user, pwd, db, enriched)
        .await
        .unwrap_or(0);

    Json(IngestResponse {
        status: "success".to_string(),
        processed: count,
    })
}