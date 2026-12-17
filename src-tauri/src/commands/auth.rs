use chrono::{Duration, Utc};
use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{
    get_req_datetime, log_activity_and_seal, now_iso, require_developer, require_session, AppState,
};
use crate::models::{AuthStatus, ChangePinInput, CreateAccountInput, SessionUser};
use crate::services::security::{hash_pin, pin_fingerprint, verify_pin};

fn validate_pin(pin: &str) -> Result<(), String> {
    if pin.len() < 4 || pin.len() > 8 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err("PIN harus terdiri dari 4 hingga 8 digit angka".into());
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.len() < 2 || trimmed.len() > 60 {
        return Err("Nama harus terdiri dari 2 hingga 60 karakter".into());
    }
    Ok(trimmed.to_string())
}

#[tauri::command]
pub fn get_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM Account", [], |r| r.get(0))
        .unwrap_or(0);
    let current_user = state
        .current_user
        .lock()
        .map_err(|e| e.to_string())?
        .clone();
    Ok(AuthStatus {
        has_accounts: count > 0,
        current_user,
    })
}

#[tauri::command]
pub fn register_first_developer(
    state: State<'_, AppState>,
    input: CreateAccountInput,
) -> Result<SessionUser, String> {
    let name = validate_name(&input.name)?;
    validate_pin(&input.pin)?;

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM Account", [], |r| r.get(0))
        .unwrap_or(0);
    if count > 0 {
        return Err("Akun Developer pertama sudah terdaftar".into());
    }

    let (pin_hash, pin_fp) = hash_pin(&input.pin)?;
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let avatar_seed = name.to_uppercase();

    conn.execute(
        "INSERT INTO Account (id, name, role, avatarSeed, pinHash, pinFingerprint, createdAt, updatedAt)
         VALUES (?1, ?2, 'DEVELOPER', ?3, ?4, ?5, ?6, ?7)",
        params![id, name, avatar_seed, pin_hash, pin_fp, now, now],
    )
    .map_err(|e| format!("Gagal mendaftarkan akun Developer: {e}"))?;

    let user = SessionUser {
        id: id.clone(),
        name: name.clone(),
        role: "DEVELOPER".to_string(),
        avatar_seed,
        created_at: now.clone(),
        updated_at: now,
    };

    log_activity_and_seal(
        &conn,
        "REGISTER_DEVELOPER",
        &format!("Akun Developer pertama ({name}) didaftarkan"),
        Some("Account"),
        Some(&id),
        None,
        Some(&user),
    )?;

    let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
    *guard = Some(user.clone());

    Ok(user)
}

#[tauri::command]
pub fn login_with_pin(state: State<'_, AppState>, pin: String) -> Result<SessionUser, String> {
    validate_pin(&pin)?;

    {
        let attempts = state.failed_pin_attempts.lock().map_err(|e| e.to_string())?;
        if let Some(until) = attempts.1 {
            if Utc::now() < until {
                let secs = (until - Utc::now()).num_seconds().max(1);
                return Err(format!(
                    "Terlalu banyak percobaan PIN gagal. Coba lagi dalam {secs} detik."
                ));
            }
        }
    }

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let fp = pin_fingerprint(&pin);
    let row: Result<(String, String, String, String, String, String, String), _> = conn.query_row(
        "SELECT id, name, role, avatarSeed, pinHash, createdAt, updatedAt
         FROM Account WHERE pinFingerprint = ?1",
        params![fp],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                get_req_datetime(r, 5)?,
                get_req_datetime(r, 6)?,
            ))
        },
    );

    let matched = match row {
        Ok((id, name, role, avatar_seed, pin_hash, created_at, updated_at))
            if verify_pin(&pin, &pin_hash) =>
        {
            Some(SessionUser {
                id,
                name,
                role,
                avatar_seed,
                created_at,
                updated_at,
            })
        }
        _ => None,
    };

    if let Some(user) = matched {
        {
            let mut attempts = state.failed_pin_attempts.lock().map_err(|e| e.to_string())?;
            *attempts = (0, None);
        }
        log_activity_and_seal(
            &conn,
            "USER_LOGIN",
            &format!("{} ({}) masuk ke aplikasi", user.name, user.role),
            Some("Account"),
            Some(&user.id),
            None,
            Some(&user),
        )?;
        let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
        *guard = Some(user.clone());
        return Ok(user);
    }

    let mut attempts = state.failed_pin_attempts.lock().map_err(|e| e.to_string())?;
    attempts.0 += 1;
    if attempts.0 >= 5 {
        attempts.1 = Some(Utc::now() + Duration::seconds(30));
        attempts.0 = 0;
        let _ = log_activity_and_seal(
            &conn,
            "LOGIN_FAILED_LOCKOUT",
            "5x percobaan login PIN gagal berturut-turut (lockout 30 detik)",
            Some("Security"),
            None,
            None,
            None,
        );
        return Err("PIN salah 5 kali. Akses dikunci selama 30 detik.".into());
    }
    Err("PIN tidak terdaftar atau salah".into())
}

#[tauri::command]
pub fn logout(state: State<'_, AppState>) -> Result<(), String> {
    let user = {
        let mut guard = state.current_user.lock().map_err(|e| e.to_string())?;
        guard.take()
    };
    if let Some(u) = user {
        let conn = state.conn.lock().map_err(|e| e.to_string())?;
        log_activity_and_seal(
            &conn,
            "USER_LOGOUT",
            &format!("{} keluar dari aplikasi", u.name),
            Some("Account"),
            Some(&u.id),
            None,
            Some(&u),
        )?;
    }
    Ok(())
}

#[tauri::command]
pub fn change_my_pin(state: State<'_, AppState>, input: ChangePinInput) -> Result<(), String> {
    let user = require_session(&state)?;
    validate_pin(&input.current_pin)?;
    validate_pin(&input.new_pin)?;
    if input.current_pin == input.new_pin {
        return Err("PIN baru tidak boleh sama dengan PIN lama".into());
    }

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let current_hash: String = conn
        .query_row(
            "SELECT pinHash FROM Account WHERE id = ?1",
            params![user.id],
            |r| r.get(0),
        )
        .map_err(|_| "Akun tidak ditemukan".to_string())?;

    if !verify_pin(&input.current_pin, &current_hash) {
        return Err("PIN lama tidak sesuai".into());
    }

    let (new_hash, new_fp) = hash_pin(&input.new_pin)?;
    let duplicate: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM Account WHERE pinFingerprint = ?1 AND id != ?2",
            params![new_fp, user.id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if duplicate > 0 {
        return Err("PIN baru sudah digunakan oleh akun lain. Gunakan PIN yang berbeda.".into());
    }

    let now = now_iso();
    conn.execute(
        "UPDATE Account SET pinHash = ?1, pinFingerprint = ?2, updatedAt = ?3 WHERE id = ?4",
        params![new_hash, new_fp, now, user.id],
    )
    .map_err(|e| format!("Gagal memperbarui PIN: {e}"))?;

    log_activity_and_seal(
        &conn,
        "CHANGE_PIN",
        &format!("{} memperbarui PIN akunnya", user.name),
        Some("Account"),
        Some(&user.id),
        None,
        Some(&user),
    )?;

    Ok(())
}

#[tauri::command]
pub fn list_accounts(state: State<'_, AppState>) -> Result<Vec<SessionUser>, String> {
    let _dev = require_developer(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, role, avatarSeed, createdAt, updatedAt
             FROM Account ORDER BY CASE WHEN role = 'DEVELOPER' THEN 0 ELSE 1 END, createdAt ASC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            Ok(SessionUser {
                id: r.get(0)?,
                name: r.get(1)?,
                role: r.get(2)?,
                avatar_seed: r.get(3)?,
                created_at: get_req_datetime(r, 4)?,
                updated_at: get_req_datetime(r, 5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(rows.flatten().collect())
}

#[tauri::command]
pub fn create_finance_account(
    state: State<'_, AppState>,
    input: CreateAccountInput,
) -> Result<SessionUser, String> {
    let dev = require_developer(&state)?;
    let name = validate_name(&input.name)?;
    validate_pin(&input.pin)?;

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let (pin_hash, pin_fp) = hash_pin(&input.pin)?;

    let duplicate: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM Account WHERE pinFingerprint = ?1",
            params![pin_fp],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if duplicate > 0 {
        return Err("PIN ini sudah digunakan oleh akun lain. Gunakan PIN unik.".into());
    }

    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let avatar_seed = name.to_uppercase();

    conn.execute(
        "INSERT INTO Account (id, name, role, avatarSeed, pinHash, pinFingerprint, createdAt, updatedAt)
         VALUES (?1, ?2, 'FINANCE', ?3, ?4, ?5, ?6, ?7)",
        params![id, name, avatar_seed, pin_hash, pin_fp, now, now],
    )
    .map_err(|e| format!("Gagal membuat akun Finance: {e}"))?;

    log_activity_and_seal(
        &conn,
        "CREATE_ACCOUNT",
        &format!("Akun Finance baru ({name}) dibuat oleh {}", dev.name),
        Some("Account"),
        Some(&id),
        None,
        Some(&dev),
    )?;

    Ok(SessionUser {
        id,
        name,
        role: "FINANCE".to_string(),
        avatar_seed,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn delete_account(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let dev = require_developer(&state)?;
    if dev.id == id {
        return Err("Akun Developer tidak dapat dihapus".into());
    }

    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let target: Result<(String, String), _> = conn.query_row(
        "SELECT name, role FROM Account WHERE id = ?1",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    );
    let (target_name, target_role) = target.map_err(|_| "Akun tidak ditemukan".to_string())?;
    if target_role == "DEVELOPER" {
        return Err("Akun Developer tidak dapat dihapus".into());
    }

    conn.execute("DELETE FROM Account WHERE id = ?1", params![id])
        .map_err(|e| format!("Gagal menghapus akun: {e}"))?;

    log_activity_and_seal(
        &conn,
        "DELETE_ACCOUNT",
        &format!("Akun Finance ({target_name}) dihapus oleh {}", dev.name),
        Some("Account"),
        Some(&id),
        None,
        Some(&dev),
    )?;

    Ok(())
}
