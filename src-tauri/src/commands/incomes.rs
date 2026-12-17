use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_req_datetime, log_activity_and_seal, require_session, now_iso, AppState};
use crate::models::{Income, IncomeInput};

#[tauri::command]
pub fn list_incomes(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<Vec<Income>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let sql = if pid.is_some() {
        "SELECT id, incomeId, date, contributor, sourceType, amount, paymentMethod, recipient,
                isDeleted, notes, projectId, createdAt, updatedAt
         FROM Income WHERE isDeleted = 0 AND projectId = ?1 ORDER BY date DESC"
    } else {
        "SELECT id, incomeId, date, contributor, sourceType, amount, paymentMethod, recipient,
                isDeleted, notes, projectId, createdAt, updatedAt
         FROM Income WHERE isDeleted = 0 ORDER BY date DESC"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Income> {
        Ok(Income {
            id: r.get(0)?,
            income_id: r.get(1)?,
            date: get_req_datetime(r, 2)?,
            contributor: r.get(3)?,
            source_type: r.get(4)?,
            amount: r.get(5)?,
            payment_method: r.get(6)?,
            recipient: r.get(7)?,
            is_deleted: r.get::<_, i64>(8)? != 0,
            notes: r.get(9)?,
            project_id: r.get(10)?,
            created_at: get_req_datetime(r, 11)?,
            updated_at: get_req_datetime(r, 12)?,
        })
    };

    let mut out = Vec::new();
    if let Some(p) = pid {
        for item in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
            out.push(item);
        }
    } else {
        for item in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
            out.push(item);
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn create_income(
    state: State<'_, AppState>,
    input: IncomeInput,
) -> Result<Income, String> {
    if input.income_id.trim().is_empty() || input.contributor.trim().is_empty() {
        return Err("ID Pemasukan dan Kontributor wajib diisi".into());
    }
    if input.amount <= 0 {
        return Err("Nominal pemasukan harus lebih besar dari 0".into());
    }
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let date = input.date.unwrap_or_else(|| now.clone());

    conn.execute(
        "INSERT INTO Income (
            id, incomeId, date, contributor, sourceType, amount, paymentMethod, recipient,
            isDeleted, notes, projectId, createdAt, updatedAt
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,0,?9,?10,?11,?11)",
        params![
            id,
            input.income_id.trim(),
            date,
            input.contributor.trim(),
            input.source_type.trim(),
            input.amount,
            input.payment_method.trim(),
            input.recipient.trim(),
            input.notes,
            input.project_id,
            now,
        ],
    )
    .map_err(|e| format!("Gagal mencatat pemasukan: {e}"))?;

    log_activity_and_seal(
        &conn,
        "RECORD_INCOME",
        &format!("Kas masuk {} dari {} sebesar Rp{}", input.income_id.trim(), input.contributor.trim(), input.amount),
        Some("Income"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    Ok(Income {
        id,
        income_id: input.income_id.trim().to_string(),
        date,
        contributor: input.contributor.trim().to_string(),
        source_type: input.source_type.trim().to_string(),
        amount: input.amount,
        payment_method: input.payment_method.trim().to_string(),
        recipient: input.recipient.trim().to_string(),
        is_deleted: false,
        notes: input.notes,
        project_id: input.project_id,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn delete_income(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let now = now_iso();
    conn.execute(
        "UPDATE Income SET isDeleted = 1, updatedAt = ?1 WHERE id = ?2",
        params![now, id],
    )
    .map_err(|e| format!("Gagal menghapus pemasukan: {e}"))?;
    log_activity_and_seal(&conn, "DELETE_INCOME", "Pemasukan dihapus", Some("Income"), Some(&id), None, Some(&actor));
    Ok(())
}
