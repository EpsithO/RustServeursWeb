use mongodb::{bson::doc, Client, options::ClientOptions};
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // 1. Remplace par tes vrais identifiants pour le test
    let user = "pastaga";
    let pwd = "pastaga";
    let db_name = "nosql51";
    let uri = format!("mongodb://{}:{}@localhost:27017/{}", user, pwd, db_name);

    println!("Tentative de connexion à {}...", uri);

    // 2. Configuration des options (optionnel, mais propre)
    let client_options = ClientOptions::parse(&uri).await?;
    let client = Client::with_options(client_options)?;

    // 3. Le test de vérité : on envoie un "ping"
    // Si MongoDB ne répond pas, cette ligne retournera une erreur après un court timeout
    client
        .database("admin")
        .run_command(doc! {"ping": 1}, None)
        .await?;

    println!("✅ Succès ! La connexion à MongoDB est établie.");

    // 4. Optionnel : Lister les bases pour confirmer l'accès
    let dbs = client.list_database_names(None, None).await?;
    println!("Bases de données trouvées : {:?}", dbs);

    Ok(())
}