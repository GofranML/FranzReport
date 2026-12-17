use chrono::Utc;
use rusqlite::{params, types::ValueRef, Connection};
use sha2::{Digest, Sha256};
use std::path::Path;
use uuid::Uuid;

const APP_PIN_PEPPER: &[u8] = b"FRANZREPORT_PIN_PEPPER_V1_9f8a7d6c5b4a3e2f";
const APP_DB_SEAL_KEY: &[u8] = b"FRANZREPORT_DB_SEAL_HMAC_V1_4c9e1a2b8d7f603e";
const PBKDF2_ITERATIONS: u32 = 120_000;

#[derive(Debug, Clone)]
pub struct DbIntegrityInfo {
    pub db_id: String,
    pub sealed_at: String,
    pub sealed_by_name: Option<String>,
    pub content_hash: String,
    pub hmac_signature: String,
}

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut key_block = [0u8; 64];
    if key.len() > 64 {
        let mut h = Sha256::new();
        h.update(key);
        let digest = h.finalize();
        key_block[..32].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    let outer_hash = outer.finalize();

    let mut out = [0u8; 32];
    out.copy_from_slice(&outer_hash);
    out
}

pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut salt_block = Vec::with_capacity(salt.len() + 4);
    salt_block.extend_from_slice(salt);
    salt_block.extend_from_slice(&1u32.to_be_bytes());

    let mut u = hmac_sha256(password, &salt_block);
    let mut t = u;
    for _ in 1..iterations {
        u = hmac_sha256(password, &u);
        for i in 0..32 {
            t[i] ^= u[i];
        }
    }
    t
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn random_bytes_32() -> Result<[u8; 32], String> {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|e| format!("Gagal menghasilkan salt acak: {e}"))?;
    Ok(buf)
}

pub fn pin_fingerprint(pin: &str) -> String {
    hex::encode(hmac_sha256(APP_PIN_PEPPER, pin.as_bytes()))
}

pub fn hash_pin(pin: &str) -> Result<(String, String), String> {
    let salt = random_bytes_32()?;
    let derived = pbkdf2_hmac_sha256(pin.as_bytes(), &salt, PBKDF2_ITERATIONS);
    let stored = format!(
        "pbkdf2_sha256${}${}${}",
        PBKDF2_ITERATIONS,
        hex::encode(salt),
        hex::encode(derived)
    );
    let fp = pin_fingerprint(pin);
    Ok((stored, fp))
}

pub fn verify_pin(pin: &str, stored_hash: &str) -> bool {
    let parts: Vec<&str> = stored_hash.split('$').collect();
    if parts.len() != 4 || parts[0] != "pbkdf2_sha256" {
        return false;
    }
    let Ok(iters) = parts[1].parse::<u32>() else {
        return false;
    };
    let Ok(salt) = hex::decode(parts[2]) else {
        return false;
    };
    let Ok(expected) = hex::decode(parts[3]) else {
        return false;
    };
    let derived = pbkdf2_hmac_sha256(pin.as_bytes(), &salt, iters);
    constant_time_eq(&derived, &expected)
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex::encode(h.finalize())
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Gagal membaca file untuk hash: {e}"))?;
    Ok(sha256_hex(&bytes))
}

fn update_hash_with_len_bytes(h: &mut Sha256, bytes: &[u8]) {
    h.update((bytes.len() as u64).to_le_bytes());
    h.update(bytes);
}

pub fn compute_database_content_hash(conn: &Connection) -> Result<String, String> {
    let tables = [
        "Account",
        "Project",
        "Budget",
        "PurchaseOrder",
        "PurchaseItem",
        "DirectExpense",
        "Payment",
        "Income",
        "Document",
        "ActivityLog",
    ];

    let mut hasher = Sha256::new();
    for table in tables {
        update_hash_with_len_bytes(&mut hasher, table.as_bytes());
        let sql = format!("SELECT * FROM \"{table}\" ORDER BY id ASC");
        let mut stmt = conn
            .prepare(&sql)
            .map_err(|e| format!("Gagal memeriksa tabel {table}: {e}"))?;
        let col_count = stmt.column_count();
        hasher.update((col_count as u32).to_le_bytes());

        let mut rows = stmt
            .query([])
            .map_err(|e| format!("Gagal membaca tabel {table}: {e}"))?;
        while let Some(row) = rows
            .next()
            .map_err(|e| format!("Gagal iterasi tabel {table}: {e}"))?
        {
            hasher.update(b"R");
            for i in 0..col_count {
                match row
                    .get_ref(i)
                    .map_err(|e| format!("Gagal baca kolom {i} pada {table}: {e}"))?
                {
                    ValueRef::Null => hasher.update(b"N"),
                    ValueRef::Integer(v) => {
                        hasher.update(b"I");
                        hasher.update(v.to_le_bytes());
                    }
                    ValueRef::Real(v) => {
                        hasher.update(b"F");
                        hasher.update(v.to_bits().to_le_bytes());
                    }
                    ValueRef::Text(b) => {
                        hasher.update(b"T");
                        update_hash_with_len_bytes(&mut hasher, b);
                    }
                    ValueRef::Blob(b) => {
                        hasher.update(b"B");
                        update_hash_with_len_bytes(&mut hasher, b);
                    }
                }
            }
        }
        hasher.update(b"EOT");
    }

    Ok(hex::encode(hasher.finalize()))
}

pub fn seal_database(
    conn: &Connection,
    actor_id: Option<&str>,
    actor_name: Option<&str>,
) -> Result<String, String> {
    let content_hash = compute_database_content_hash(conn)?;
    let existing_db_id: Option<String> = conn
        .query_row(
            "SELECT dbId FROM _franz_integrity WHERE id = 1",
            [],
            |r| r.get(0),
        )
        .ok();
    let db_id = existing_db_id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let sealed_at = Utc::now().to_rfc3339();
    let payload = format!("V1|{}|{}|{}", db_id, sealed_at, content_hash);
    let hmac_signature = hex::encode(hmac_sha256(APP_DB_SEAL_KEY, payload.as_bytes()));

    conn.execute(
        "INSERT INTO _franz_integrity (id, schemaVersion, dbId, sealedAt, sealedById, sealedByName, contentHash, hmacSignature)
         VALUES (1, '1', ?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET
            dbId = excluded.dbId,
            sealedAt = excluded.sealedAt,
            sealedById = excluded.sealedById,
            sealedByName = excluded.sealedByName,
            contentHash = excluded.contentHash,
            hmacSignature = excluded.hmacSignature",
        params![db_id, sealed_at, actor_id, actor_name, content_hash, hmac_signature],
    )
    .map_err(|e| format!("Gagal menyegel integritas database: {e}"))?;

    Ok(hmac_signature)
}

pub fn verify_database_integrity(conn: &Connection) -> Result<DbIntegrityInfo, String> {
    let row: Result<(String, String, Option<String>, String, String), _> = conn.query_row(
        "SELECT dbId, sealedAt, sealedByName, contentHash, hmacSignature FROM _franz_integrity WHERE id = 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    );

    let (db_id, sealed_at, sealed_by_name, stored_content_hash, stored_hmac) =
        row.map_err(|_| "Tanda tangan integritas (_franz_integrity) tidak ditemukan".to_string())?;

    let actual_content_hash = compute_database_content_hash(conn)?;
    if !constant_time_eq(actual_content_hash.as_bytes(), stored_content_hash.as_bytes()) {
        return Err("Hash isi database tidak cocok (terdeteksi modifikasi eksternal)".into());
    }

    let payload = format!("V1|{}|{}|{}", db_id, sealed_at, actual_content_hash);
    let expected_hmac = hex::encode(hmac_sha256(APP_DB_SEAL_KEY, payload.as_bytes()));
    if !constant_time_eq(expected_hmac.as_bytes(), stored_hmac.as_bytes()) {
        return Err("Tanda tangan kriptografi HMAC tidak valid (database palsu)".into());
    }

    Ok(DbIntegrityInfo {
        db_id,
        sealed_at,
        sealed_by_name,
        content_hash: actual_content_hash,
        hmac_signature: stored_hmac,
    })
}
