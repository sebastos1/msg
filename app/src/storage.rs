use crate::crypto::KeyBundle;
use sha2::{Digest, Sha256};
use sqlx::{Row, sqlite::SqlitePool};
use std::path::PathBuf;

pub struct KeyStorage {
    pool: SqlitePool,
}

impl KeyStorage {
    pub async fn new(username: &str) -> Result<Self, sqlx::Error> {
        let mut db_path = PathBuf::from("keys");
        std::fs::create_dir_all(&db_path).map_err(|e| sqlx::Error::Io(e))?;

        let mut hasher = Sha256::new();
        hasher.update(username.as_bytes());
        let username_hash = format!("{:x}", hasher.finalize());
        db_path.push(format!("{}.db", &username_hash[..16]));

        if !db_path.exists() {
            std::fs::File::create(&db_path).map_err(|e| sqlx::Error::Io(e))?;
        }

        let database_url = format!("sqlite:{}", db_path.display());
        let pool = SqlitePool::connect(&database_url).await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS id_keys (
                id INTEGER PRIMARY KEY,
                username TEXT NOT NULL,
                private BLOB NOT NULL,
                public BLOB NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
        )
        .execute(&pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS signed_keys (
                id INTEGER PRIMARY KEY,
                private_key BLOB NOT NULL,
                public_key BLOB NOT NULL,
                signature BLOB NOT NULL,
                timestamp INTEGER NOT NULL
            )",
        )
        .execute(&pool)
        .await?;

        sqlx::query(
            "CREATE TABLE IF NOT EXISTS ot_keys (
                id INTEGER PRIMARY KEY,
                private_key BLOB NOT NULL,
                public_key BLOB NOT NULL,
                used BOOLEAN DEFAULT FALSE
            )",
        )
        .execute(&pool)
        .await?;

        Ok(KeyStorage { pool })
    }

    pub async fn store_keys(&self, username: &str, keys: &KeyBundle) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        sqlx::query("INSERT OR REPLACE INTO id_keys (username, private, public) VALUES (?, ?, ?)")
            .bind(username)
            .bind(&keys.id_key.private[..])
            .bind(&keys.id_key.public[..])
            .execute(&mut *tx)
            .await?;

        sqlx::query("DELETE FROM signed_keys").execute(&mut *tx).await?;
        sqlx::query("INSERT INTO signed_keys (private_key, public_key, signature, timestamp) VALUES (?, ?, ?, ?)")
            .bind(&keys.signed_key.keypair.private[..])
            .bind(&keys.signed_key.keypair.public[..])
            .bind(&keys.signed_key.signature[..])
            .bind(keys.signed_key.timestamp as i64)
            .execute(&mut *tx)
            .await?;

        sqlx::query("DELETE FROM ot_keys").execute(&mut *tx).await?;
        for prekey in &keys.ot_keys {
            sqlx::query("INSERT INTO ot_keys (private_key, public_key) VALUES (?, ?)")
                .bind(&prekey.private[..])
                .bind(&prekey.public[..])
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;
        println!("Stored keys locally for user: {}", username);
        Ok(())
    }

    pub async fn load_keys(&self, username: &str) -> Result<Option<KeyBundle>, sqlx::Error> {
        let identity_row = sqlx::query("SELECT private, public FROM id_keys WHERE username = ?")
            .bind(username)
            .fetch_optional(&self.pool)
            .await?;

        let (identity_private, identity_public) = match identity_row {
            Some(row) => {
                let private: Vec<u8> = row.get("private");
                let public: Vec<u8> = row.get("public");
                (private, public)
            }
            None => return Ok(None),
        };

        let signed_row = sqlx::query("SELECT private_key, public_key, signature, timestamp FROM signed_keys LIMIT 1")
            .fetch_one(&self.pool)
            .await?;
        let spk_private: Vec<u8> = signed_row.get("private_key");
        let spk_public: Vec<u8> = signed_row.get("public_key");
        let signature: Vec<u8> = signed_row.get("signature");
        let timestamp: i64 = signed_row.get("timestamp");

        let ot_rows = sqlx::query("SELECT private_key, public_key FROM ot_keys WHERE used = FALSE")
            .fetch_all(&self.pool)
            .await?;

        let ot_keys: Vec<crate::crypto::PreKey> = ot_rows
            .into_iter()
            .map(|row| {
                let private: Vec<u8> = row.get("private_key");
                let public: Vec<u8> = row.get("public_key");
                crate::crypto::PreKey {
                    private: private.try_into().unwrap(),
                    public: public.try_into().unwrap(),
                }
            })
            .collect();

        let keys = KeyBundle {
            id_key: crate::crypto::IdKey {
                private: identity_private.try_into().unwrap(),
                public: identity_public.try_into().unwrap(),
            },
            signed_key: crate::crypto::SignedPreKey {
                keypair: crate::crypto::PreKey {
                    private: spk_private.try_into().unwrap(),
                    public: spk_public.try_into().unwrap(),
                },
                signature: signature.try_into().unwrap(),
                timestamp: timestamp as u64,
            },
            ot_keys,
        };

        println!("Loaded keys from local storage for user: {}", username);
        Ok(Some(keys))
    }
}
