use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_req_datetime, log_activity_and_seal, require_session, now_iso, AppState};
use crate::models::{Budget, BudgetInput};

#[tauri::command]
pub fn list_budgets(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<Vec<Budget>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let sql = if pid.is_some() {
        "SELECT id, category, allocatedAmount, notes, projectId, createdAt, updatedAt
         FROM Budget WHERE projectId = ?1 ORDER BY category ASC"
    } else {
        "SELECT id, category, allocatedAmount, notes, projectId, createdAt, updatedAt
         FROM Budget ORDER BY category ASC"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Budget> {
        Ok(Budget {
            id: r.get(0)?,
            category: r.get(1)?,
            allocated_amount: r.get(2)?,
            notes: r.get(3)?,
            project_id: r.get(4)?,
            created_at: get_req_datetime(r, 5)?,
            updated_at: get_req_datetime(r, 6)?,
        })
    };

    let mut out = Vec::new();
    if let Some(p) = pid {
        for b in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
            out.push(b);
        }
    } else {
        for b in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
            out.push(b);
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn create_budget(
    state: State<'_, AppState>,
    input: BudgetInput,
) -> Result<Budget, String> {
    if input.category.trim().is_empty() {
        return Err("Nama kategori wajib diisi".into());
    }
    if input.allocated_amount < 0 {
        return Err("Pagu anggaran tidak boleh negatif".into());
    }
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = now_iso();

    conn.execute(
        "INSERT INTO Budget (id, category, allocatedAmount, notes, projectId, createdAt, updatedAt)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            input.category.trim(),
            input.allocated_amount,
            input.notes,
            input.project_id,
            now,
            now,
        ],
    )
    .map_err(|e| format!("Gagal menyimpan anggaran: {e}"))?;

    log_activity_and_seal(
        &conn,
        "CREATE_BUDGET",
        &format!("Alokasi anggaran kategori {} dibuat", input.category.trim()),
        Some("Budget"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    Ok(Budget {
        id,
        category: input.category.trim().to_string(),
        allocated_amount: input.allocated_amount,
        notes: input.notes,
        project_id: input.project_id,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn update_budget(
    state: State<'_, AppState>,
    id: String,
    input: BudgetInput,
) -> Result<Budget, String> {
    if input.allocated_amount < 0 {
        return Err("Pagu anggaran tidak boleh negatif".into());
    }
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let now = now_iso();

    let updated = conn
        .execute(
            "UPDATE Budget SET category = ?1, allocatedAmount = ?2, notes = ?3, projectId = ?4, updatedAt = ?5
             WHERE id = ?6",
            params![
                input.category.trim(),
                input.allocated_amount,
                input.notes,
                input.project_id,
                now,
                id,
            ],
        )
        .map_err(|e| format!("Gagal memperbarui anggaran: {e}"))?;

    if updated == 0 {
        return Err("Kategori anggaran tidak ditemukan".into());
    }

    log_activity_and_seal(
        &conn,
        "UPDATE_BUDGET",
        &format!("Alokasi anggaran kategori {} diperbarui", input.category.trim()),
        Some("Budget"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    Ok(Budget {
        id,
        category: input.category.trim().to_string(),
        allocated_amount: input.allocated_amount,
        notes: input.notes,
        project_id: input.project_id,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn delete_budget(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM Budget WHERE id = ?1", params![id])
        .map_err(|e| format!("Gagal menghapus anggaran: {e}"))?;
    log_activity_and_seal(&conn, "DELETE_BUDGET", "Kategori anggaran dihapus", Some("Budget"), Some(&id), None, Some(&actor));
    Ok(())
}
