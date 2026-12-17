use std::path::Path;
use tauri::State;

use crate::db::{
    import_legacy_database as db_import, log_activity_and_seal, require_developer, require_session,
    restore_signed_database as db_restore, AppState,
};
use crate::models::{DbInfo, ImportSummary};
use crate::services::{csv_export, excel, pdf, security};

#[tauri::command]
pub fn export_excel_report(
    state: State<'_, AppState>,
    project_id: Option<String>,
    output_path: String,
) -> Result<String, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let seal_hash = security::seal_database(&conn, Some(&actor.id), Some(&actor.name))?;
    let path = Path::new(&output_path);
    excel::generate_excel_workbook(&conn, project_id.as_deref(), path, &actor, &seal_hash)?;
    log_activity_and_seal(
        &conn,
        "EXPORT_EXCEL",
        &format!("Laporan Excel ber-watermark diekspor ke {}", output_path),
        Some("Report"),
        None,
        None,
        Some(&actor),
    )?;
    Ok(output_path)
}

#[tauri::command]
pub fn export_pdf_report(
    state: State<'_, AppState>,
    project_id: Option<String>,
    output_path: String,
) -> Result<String, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let seal_hash = security::seal_database(&conn, Some(&actor.id), Some(&actor.name))?;
    let path = Path::new(&output_path);
    pdf::generate_pdf_report(&conn, project_id.as_deref(), path, &actor, &seal_hash)?;
    log_activity_and_seal(
        &conn,
        "EXPORT_PDF",
        &format!("Laporan PDF ber-watermark diekspor ke {}", output_path),
        Some("Report"),
        None,
        None,
        Some(&actor),
    )?;
    Ok(output_path)
}

#[tauri::command]
pub fn export_csv_report(
    state: State<'_, AppState>,
    entity: String,
    project_id: Option<String>,
    output_path: String,
) -> Result<usize, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let path = Path::new(&output_path);
    let count = csv_export::export_csv(&conn, &entity, project_id.as_deref(), path)?;
    log_activity_and_seal(
        &conn,
        "EXPORT_CSV",
        &format!("Ekspor CSV ({entity}, {count} baris) ke {output_path}"),
        Some("Report"),
        None,
        None,
        Some(&actor),
    )?;
    Ok(count)
}

#[tauri::command]
pub fn import_legacy_database(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<ImportSummary, String> {
    let actor = require_developer(&state)?;
    let mut conn = state.conn.lock().map_err(|e| e.to_string())?;
    let path = Path::new(&source_path);
    if !path.exists() {
        return Err("File database sumber tidak ditemukan".into());
    }
    db_import(&mut conn, path, &state.uploads_dir, &actor)
}

#[tauri::command]
pub fn restore_signed_database(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<ImportSummary, String> {
    let actor = require_session(&state)?;
    let mut conn = state.conn.lock().map_err(|e| e.to_string())?;
    let path = Path::new(&source_path);
    if !path.exists() {
        return Err("File database sumber tidak ditemukan".into());
    }
    db_restore(&mut conn, path, &actor)
}

#[tauri::command]
pub fn backup_database(
    state: State<'_, AppState>,
    output_path: String,
) -> Result<String, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    log_activity_and_seal(
        &conn,
        "BACKUP_DATABASE",
        &format!("Cadangan database tersegel dibuat ke {output_path}"),
        Some("Database"),
        None,
        None,
        Some(&actor),
    )?;
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .map_err(|e| format!("Gagal flush WAL sebelum backup: {e}"))?;
    std::fs::copy(&state.db_path, &output_path)
        .map_err(|e| format!("Gagal mencadangkan database: {e}"))?;
    Ok(output_path)
}

#[tauri::command]
pub fn get_db_info(state: State<'_, AppState>) -> Result<DbInfo, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let db_size_bytes = std::fs::metadata(&state.db_path).map(|m| m.len()).unwrap_or(0);
    let project_count: i64 = conn.query_row("SELECT COUNT(*) FROM Project", [], |r| r.get(0)).unwrap_or(0);
    let po_count: i64 = conn.query_row("SELECT COUNT(*) FROM PurchaseOrder WHERE isDeleted = 0", [], |r| r.get(0)).unwrap_or(0);
    let expense_count: i64 = conn.query_row("SELECT COUNT(*) FROM DirectExpense WHERE isDeleted = 0", [], |r| r.get(0)).unwrap_or(0);
    let payment_count: i64 = conn.query_row("SELECT COUNT(*) FROM Payment", [], |r| r.get(0)).unwrap_or(0);
    let income_count: i64 = conn.query_row("SELECT COUNT(*) FROM Income WHERE isDeleted = 0", [], |r| r.get(0)).unwrap_or(0);

    let integrity = security::verify_database_integrity(&conn);
    let (integrity_valid, last_sealed_at, seal_hash_short) = match integrity {
        Ok(info) => (
            true,
            Some(info.sealed_at),
            Some(info.hmac_signature.chars().take(16).collect()),
        ),
        Err(_) => (false, None, None),
    };

    Ok(DbInfo {
        db_path: state.db_path.to_string_lossy().to_string(),
        uploads_dir: state.uploads_dir.to_string_lossy().to_string(),
        db_size_bytes,
        project_count,
        po_count,
        expense_count,
        payment_count,
        income_count,
        integrity_valid,
        last_sealed_at,
        seal_hash_short,
    })
}
