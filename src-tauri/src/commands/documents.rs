use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::params;
use std::path::Path;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_req_datetime, log_activity_and_seal, require_session, now_iso, AppState};
use crate::models::Document;

fn guess_mime(path: &Path) -> String {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("png") => "image/png".to_string(),
        Some("jpg") | Some("jpeg") => "image/jpeg".to_string(),
        Some("webp") => "image/webp".to_string(),
        Some("pdf") => "application/pdf".to_string(),
        _ => "application/octet-stream".to_string(),
    }
}

#[tauri::command]
pub fn list_documents(state: State<'_, AppState>) -> Result<Vec<Document>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, originalName, storedFilename, filePath, fileSize, mimeType, createdAt,
                    orderId, directExpenseId, incomeId, paymentId
             FROM Document ORDER BY createdAt DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            Ok(Document {
                id: r.get(0)?,
                original_name: r.get(1)?,
                stored_filename: r.get(2)?,
                file_path: r.get(3)?,
                file_size: r.get(4)?,
                mime_type: r.get(5)?,
                created_at: get_req_datetime(r, 6)?,
                order_id: r.get(7)?,
                direct_expense_id: r.get(8)?,
                income_id: r.get(9)?,
                payment_id: r.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(rows.flatten().collect())
}

#[tauri::command]
pub fn attach_document(
    state: State<'_, AppState>,
    source_path: String,
    order_id: Option<String>,
    direct_expense_id: Option<String>,
    income_id: Option<String>,
    payment_id: Option<String>,
) -> Result<Document, String> {
    let src = Path::new(&source_path);
    if !src.exists() {
        return Err("File sumber tidak ditemukan".into());
    }

    std::fs::create_dir_all(&state.uploads_dir).map_err(|e| e.to_string())?;
    let original_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("dokumen")
        .to_string();
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    let stored_filename = format!("{}{}", Uuid::new_v4(), ext);
    let dest = state.uploads_dir.join(&stored_filename);

    std::fs::copy(src, &dest).map_err(|e| format!("Gagal menyalin file dokumen: {e}"))?;
    let file_size = std::fs::metadata(&dest).map(|m| m.len() as i64).unwrap_or(0);
    let mime_type = guess_mime(&dest);
    let file_path = dest.to_string_lossy().to_string();

    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO Document (
            id, originalName, storedFilename, filePath, fileSize, mimeType, createdAt,
            orderId, directExpenseId, incomeId, paymentId
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            id,
            original_name,
            stored_filename,
            file_path,
            file_size,
            mime_type,
            now,
            order_id,
            direct_expense_id,
            income_id,
            payment_id,
        ],
    )
    .map_err(|e| format!("Gagal menyimpan metadata dokumen: {e}"))?;

    log_activity_and_seal(
        &conn,
        "UPLOAD_DOCUMENT",
        &format!("Dokumen {original_name} diunggah"),
        Some("Document"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    Ok(Document {
        id,
        original_name,
        stored_filename,
        file_path,
        file_size,
        mime_type,
        created_at: now,
        order_id,
        direct_expense_id,
        income_id,
        payment_id,
    })
}

#[tauri::command]
pub fn read_document_base64(file_path: String) -> Result<String, String> {
    let bytes = std::fs::read(&file_path).map_err(|e| format!("Gagal membaca file: {e}"))?;
    Ok(STANDARD.encode(bytes))
}

#[tauri::command]
pub fn delete_document(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let path_opt: Option<String> = conn
        .query_row("SELECT filePath FROM Document WHERE id = ?1", params![id], |r| r.get(0))
        .ok();
    conn.execute("DELETE FROM Document WHERE id = ?1", params![id])
        .map_err(|e| format!("Gagal menghapus dokumen: {e}"))?;
    if let Some(p) = path_opt {
        let _ = std::fs::remove_file(p);
    }
    log_activity_and_seal(&conn, "DELETE_DOCUMENT", "Dokumen dihapus", Some("Document"), Some(&id), None, Some(&actor));
    Ok(())
}
