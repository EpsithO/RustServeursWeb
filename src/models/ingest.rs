use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct IngestRequest {
    #[serde(rename = "session_id")]
    pub session_id: String,
    pub platform: String,
    pub runtime: String,
    pub game: String,
    pub ts: i64,
    pub batch: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct IngestResponse {
    pub status: String,
    pub processed: usize,
}