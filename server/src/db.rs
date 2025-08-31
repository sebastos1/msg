use sqlx::Row;
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn get_public_keys(
    pool: &SqlitePool,
    username: &str,
) -> Result<Option<(Vec<u8>, Vec<u8>, Vec<u8>, Vec<Vec<u8>>)>, sqlx::Error> {
    let user_keys = sqlx::query(
        "SELECT uk.id_key, uk.signed_key, uk.signature 
         FROM keys uk 
         JOIN users u ON uk.user_id = u.id 
         WHERE u.username = ?",
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;

    let (id_key, signed_key, signature) = match user_keys {
        Some(row) => {
            let identity: Vec<u8> = row.get("id_key");
            let key: Vec<u8> = row.get("signed_key");
            let sig: Vec<u8> = row.get("signature");
            (identity, key, sig)
        }
        None => return Ok(None),
    };

    let one_time_keys = sqlx::query(
        "SELECT otk.key 
         FROM ot_keys otk 
         JOIN users u ON otk.user_id = u.id 
         WHERE u.username = ? AND otk.used = FALSE",
    )
    .bind(username)
    .fetch_all(pool)
    .await?;

    let ot_keys: Vec<Vec<u8>> = one_time_keys
        .into_iter()
        .map(|row| row.get("key"))
        .collect();

    Ok(Some((id_key, signed_key, signature, ot_keys)))
}

pub async fn setup_database(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            username TEXT UNIQUE NOT NULL,
            password_hash TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sessions (
            token TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            expires_at DATETIME NOT NULL,
            FOREIGN KEY (user_id) REFERENCES users (id)
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS keys (
            user_id TEXT PRIMARY KEY,
            id_key BLOB NOT NULL,
            signed_key BLOB NOT NULL,
            signature BLOB NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users (id)
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS ot_keys (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id TEXT NOT NULL,
            key BLOB NOT NULL,
            used BOOLEAN DEFAULT FALSE,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users (id)
        )",
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn create_user(
    pool: &SqlitePool,
    username: &str,
    password_hash: &str,
    id_key: &[u8; 32],
    signed_key: &[u8; 32],
    signature: &[u8; 64],
    ot_keys: &[[u8; 32]],
) -> Result<Uuid, sqlx::Error> {
    let user_id = Uuid::new_v4();

    let mut tx = pool.begin().await?;

    sqlx::query("INSERT INTO users (id, username, password_hash) VALUES (?, ?, ?)")
        .bind(user_id.to_string())
        .bind(username)
        .bind(password_hash)
        .execute(&mut *tx)
        .await?;

    sqlx::query("INSERT INTO keys (user_id, id_key, signed_key, signature) VALUES (?, ?, ?, ?)")
        .bind(user_id.to_string())
        .bind(&id_key[..])
        .bind(&signed_key[..])
        .bind(&signature[..])
        .execute(&mut *tx)
        .await?;

    for key in ot_keys {
        sqlx::query("INSERT INTO ot_keys (user_id, key) VALUES (?, ?)")
            .bind(user_id.to_string())
            .bind(&key[..])
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    println!("Created user {} with ID {}", username, user_id);
    Ok(user_id)
}

pub async fn get_user_by_username(
    pool: &SqlitePool,
    username: &str,
) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    let row = sqlx::query("SELECT id, password_hash FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(|r| {
        let id_str: String = r.get("id");
        let password_hash: String = r.get("password_hash");
        (Uuid::parse_str(&id_str).unwrap(), password_hash)
    }))
}

pub async fn create_session(pool: &SqlitePool, user_id: Uuid) -> Result<String, sqlx::Error> {
    let token = Uuid::new_v4().to_string();
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(24);
    let expires_at_str = expires_at.to_rfc3339();

    sqlx::query("INSERT INTO sessions (token, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(&token)
        .bind(user_id.to_string())
        .bind(expires_at_str)
        .execute(pool)
        .await?;

    Ok(token)
}
