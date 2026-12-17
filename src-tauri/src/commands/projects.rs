use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_opt_datetime, get_req_datetime, log_activity_and_seal, now_iso, require_session, AppState};
use crate::models::{Project, ProjectInput, ProjectMetrics, ProjectWithMetrics};
use crate::services::financial;

#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> Result<Vec<ProjectWithMetrics>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, code, name, description, clientName, targetBudget, status, startDate, endDate, createdAt, updatedAt
             FROM Project ORDER BY createdAt DESC",
        )
        .map_err(|e| e.to_string())?;

    let projects: Vec<Project> = stmt
        .query_map([], |r| {
            Ok(Project {
                id: r.get(0)?,
                code: r.get(1)?,
                name: r.get(2)?,
                description: r.get(3)?,
                client_name: r.get(4)?,
                target_budget: r.get(5)?,
                status: r.get(6)?,
                start_date: get_opt_datetime(r, 7)?,
                end_date: get_opt_datetime(r, 8)?,
                created_at: get_req_datetime(r, 9)?,
                updated_at: get_req_datetime(r, 10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let mut out = Vec::with_capacity(projects.len());
    for p in projects {
        let sum = financial::get_summary_metrics(&conn, Some(&p.id))?;
        out.push(ProjectWithMetrics {
            project: p,
            metrics: ProjectMetrics {
                total_budget: sum.total_budget,
                realized_expenses: sum.total_realized_expenses,
                cash_outflow: sum.total_cash_outflow,
                remaining_budget: sum.remaining_budget,
                utilization_rate: sum.budget_utilization_rate,
                available_cash_balance: sum.available_cash_balance,
                po_count: sum.total_purchase_orders,
                expense_count: sum.total_direct_expenses,
            },
        });
    }
    Ok(out)
}

#[tauri::command]
pub fn create_project(
    state: State<'_, AppState>,
    input: ProjectInput,
) -> Result<Project, String> {
    if input.code.trim().is_empty() || input.name.trim().is_empty() {
        return Err("Kode dan Nama Proyek wajib diisi".into());
    }
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let status = input.status.unwrap_or_else(|| "ACTIVE".to_string());

    conn.execute(
        "INSERT INTO Project (id, code, name, description, clientName, targetBudget, status, startDate, endDate, createdAt, updatedAt)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            id,
            input.code.trim(),
            input.name.trim(),
            input.description,
            input.client_name,
            input.target_budget,
            status,
            input.start_date,
            input.end_date,
            now,
            now,
        ],
    )
    .map_err(|e| format!("Gagal membuat proyek: {e}"))?;

    log_activity_and_seal(
        &conn,
        "CREATE_PROJECT",
        &format!("Proyek {} ({}) dibuat", input.code.trim(), input.name.trim()),
        Some("Project"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    Ok(Project {
        id,
        code: input.code.trim().to_string(),
        name: input.name.trim().to_string(),
        description: input.description,
        client_name: input.client_name,
        target_budget: input.target_budget,
        status,
        start_date: input.start_date,
        end_date: input.end_date,
        created_at: now.clone(),
        updated_at: now,
    })
}

#[tauri::command]
pub fn update_project(
    state: State<'_, AppState>,
    id: String,
    input: ProjectInput,
) -> Result<Project, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let now = now_iso();
    let status = input.status.unwrap_or_else(|| "ACTIVE".to_string());

    let updated = conn
        .execute(
            "UPDATE Project SET code = ?1, name = ?2, description = ?3, clientName = ?4,
             targetBudget = ?5, status = ?6, startDate = ?7, endDate = ?8, updatedAt = ?9
             WHERE id = ?10",
            params![
                input.code.trim(),
                input.name.trim(),
                input.description,
                input.client_name,
                input.target_budget,
                status,
                input.start_date,
                input.end_date,
                now,
                id,
            ],
        )
        .map_err(|e| format!("Gagal memperbarui proyek: {e}"))?;

    if updated == 0 {
        return Err("Proyek tidak ditemukan".into());
    }

    log_activity_and_seal(
        &conn,
        "UPDATE_PROJECT",
        &format!("Proyek {} ({}) diperbarui", input.code.trim(), input.name.trim()),
        Some("Project"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    let created_at: String = conn
        .query_row("SELECT createdAt FROM Project WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or_else(|_| now.clone());

    Ok(Project {
        id,
        code: input.code.trim().to_string(),
        name: input.name.trim().to_string(),
        description: input.description,
        client_name: input.client_name,
        target_budget: input.target_budget,
        status,
        start_date: input.start_date,
        end_date: input.end_date,
        created_at,
        updated_at: now,
    })
}

#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let name: String = conn
        .query_row("SELECT code || ' - ' || name FROM Project WHERE id = ?1", params![id], |r| {
            r.get(0)
        })
        .unwrap_or_else(|_| id.clone());

    conn.execute("DELETE FROM Project WHERE id = ?1", params![id])
        .map_err(|e| format!("Gagal menghapus proyek: {e}"))?;

    log_activity_and_seal(
        &conn,
        "DELETE_PROJECT",
        &format!("Proyek {name} dihapus"),
        Some("Project"),
        Some(&id),
        None,
        Some(&actor),
    )?;
    Ok(())
}
