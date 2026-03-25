use crate::db::mongo::insert_batch;
use serde_json::Value;

pub async fn handle_ingest(
    user: &str,
    pwd: &str,
    db: &str,
    batch: Vec<Value>,
) -> usize {

    insert_batch(user, pwd, db, batch)
        .await
        .unwrap_or(0)
}