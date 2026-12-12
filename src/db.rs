use sqlx::any::{install_default_drivers, AnyPoolOptions, AnyRow};
use sqlx::Row;

use crate::types::{Db, EngineError, Meta, Registration, Status, StoredLicence};

const SCHEMA: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS keygate_registrations (
        id  VARCHAR(255) PRIMARY KEY,
        status      VARCHAR(16)  NOT NULL,
        created_at BIGINT       NOT NULL,
        meta       TEXT         NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS keygate_licences (
        id  VARCHAR(255) PRIMARY KEY,
        token      TEXT         NOT NULL,
        perms      BIGINT       NOT NULL,
        issued_at  BIGINT       NOT NULL,
        expires_at BIGINT       NOT NULL,
        revoked    BIGINT       NOT NULL,
        meta       TEXT         NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS keygate_revoked_kids (
        kid VARCHAR(255) PRIMARY KEY
    )",
];

fn to_db(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn from_db(n: i64) -> u64 {
    u64::try_from(n).unwrap_or(0)
}

fn meta_to_db(meta: &Meta) -> Result<String, EngineError> {
    serde_json::to_string(meta).map_err(|e| EngineError::Storage(e.to_string()))
}

fn meta_from_db(s: &str) -> Result<Meta, EngineError> {
    serde_json::from_str(s).map_err(|e| EngineError::Storage(e.to_string()))
}

impl Db {
    pub async fn connect(url: &str) -> Result<Self, EngineError> {
        install_default_drivers();
        let mut opts = AnyPoolOptions::new();
        if url.contains(":memory:") {
            opts = opts
                .max_connections(1)
                .idle_timeout(None)
                .max_lifetime(None);
        }
        let pool = opts.connect(url).await?;
        for stmt in SCHEMA {
            sqlx::query(stmt).execute(&pool).await?;
        }
        Ok(Db { pool })
    }

    pub async fn upsert_machine(&self, m: &Registration) -> Result<(), EngineError> {
        sqlx::query(
            "INSERT INTO keygate_registrations (id, status, created_at, meta)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (id) DO UPDATE SET
                status = excluded.status, created_at = excluded.created_at, meta = excluded.meta",
        )
        .bind(&m.id)
        .bind(m.status.as_str())
        .bind(to_db(m.created_at))
        .bind(meta_to_db(&m.meta)?)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn set_status(&self, id: &str, status: Status) -> Result<(), EngineError> {
        sqlx::query("UPDATE keygate_registrations SET status = $1 WHERE id = $2")
            .bind(status.as_str())
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_machine(&self, id: &str) -> Result<Option<Registration>, EngineError> {
        let row = sqlx::query(
            "SELECT id, status, created_at, meta FROM keygate_registrations WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        row.map(|r| registration_from_row(&r)).transpose()
    }

    pub async fn put_licence(&self, l: &StoredLicence) -> Result<(), EngineError> {
        sqlx::query(
            "INSERT INTO keygate_licences
                (id, token, perms, issued_at, expires_at, revoked, meta)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (id) DO UPDATE SET
                token = excluded.token, perms = excluded.perms, issued_at = excluded.issued_at,
                expires_at = excluded.expires_at, revoked = excluded.revoked, meta = excluded.meta",
        )
        .bind(&l.id)
        .bind(&l.token)
        .bind(i64::from(l.perms))
        .bind(to_db(l.issued_at))
        .bind(to_db(l.expires_at))
        .bind(i64::from(l.revoked))
        .bind(meta_to_db(&l.meta)?)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_licence(&self, id: &str) -> Result<Option<StoredLicence>, EngineError> {
        let row = sqlx::query(
            "SELECT id, token, perms, issued_at, expires_at, revoked, meta
             FROM keygate_licences WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        row.map(|r| licence_from_row(&r)).transpose()
    }

    pub async fn mark_licence_revoked(&self, id: &str) -> Result<(), EngineError> {
        sqlx::query("UPDATE keygate_licences SET revoked = 1 WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn revoked_kids(&self) -> Result<Vec<String>, EngineError> {
        let rows = sqlx::query("SELECT kid FROM keygate_revoked_kids ORDER BY kid")
            .fetch_all(&self.pool)
            .await?;
        rows.iter()
            .map(|r| r.try_get::<String, _>("kid").map_err(Into::into))
            .collect()
    }

    pub async fn add_revoked_kid(&self, kid: &str) -> Result<(), EngineError> {
        sqlx::query(
            "INSERT INTO keygate_revoked_kids (kid) VALUES ($1) ON CONFLICT (kid) DO NOTHING",
        )
        .bind(kid)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

fn registration_from_row(r: &AnyRow) -> Result<Registration, EngineError> {
    Ok(Registration {
        id: r.try_get("id")?,
        status: Status::parse(&r.try_get::<String, _>("status")?)?,
        created_at: from_db(r.try_get("created_at")?),
        meta: meta_from_db(&r.try_get::<String, _>("meta")?)?,
    })
}

fn licence_from_row(r: &AnyRow) -> Result<StoredLicence, EngineError> {
    Ok(StoredLicence {
        id: r.try_get("id")?,
        token: r.try_get("token")?,
        perms: r.try_get::<i64, _>("perms")? as u32,
        issued_at: from_db(r.try_get("issued_at")?),
        expires_at: from_db(r.try_get("expires_at")?),
        revoked: r.try_get::<i64, _>("revoked")? != 0,
        meta: meta_from_db(&r.try_get::<String, _>("meta")?)?,
    })
}
