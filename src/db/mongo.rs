use mongodb::{Client, Collection};
use serde_json::Value;

pub async fn insert_batch(
    user: &str,
    pwd: &str,
    db_name: &str,
    data: Vec<Value>,
) -> mongodb::error::Result<usize> {

    let uri = format!(
        "mongodb://{}:{}@localhost:27017",
        user, pwd
    );

    let client = Client::with_uri_str(uri).await?;
    let db = client.database(db_name);
    let collection: Collection<Value> = db.collection("metrics");

    let res = collection.insert_many(data, None).await?;

    Ok(res.inserted_ids.len())
}