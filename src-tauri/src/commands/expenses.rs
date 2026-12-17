use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_req_datetime, log_activity_and_seal, require_session, now_iso, AppState};
use crate::models::{DirectExpense, ExpenseInput};

#[tauri::command]
pub fn list_expenses(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<Vec<DirectExpense>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let sql = if pid.is_some() {
        "SELECT id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
         FROM DirectExpense WHERE isDeleted = 0 AND projectId = ?1 ORDER BY expenseDate DESC"
    } else {
        "SELECT id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
         FROM DirectExpense WHERE isDeleted = 0 ORDER BY expenseDate DESC"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<DirectExpense> {
        Ok(DirectExpense {
            id: r.get(0)?,
            expense_number: r.get(1)?,
            expense_date: get_req_datetime(r, 2)?,
            title: r.get(3)?,
            category: r.get(4)?,
            amount: r.get(5)?,
            paid_amount: r.get(6)?,
            remaining_payment: r.get(7)?,
            payment_status: r.get(8)?,
            payee: r.get(9)?,
            purchaser_name: r.get(10)?,
            is_deleted: r.get::<_, i64>(11)? != 0,
            notes: r.get(12)?,
            project_id: r.get(13)?,
            created_at: get_req_datetime(r, 14)?,
            updated_at: get_req_datetime(r, 15)?,
            payments: Vec::new(),
            documents: Vec::new(),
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
pub fn create_expense(
    state: State<'_, AppState>,
    input: ExpenseInput,
) -> Result<DirectExpense, String> {
    if input.expense_number.trim().is_empty() || input.title.trim().is_empty() {
        return Err("Nomor dan Judul Pengeluaran wajib diisi".into());
    }
    if input.amount < 0 {
        return Err("Nominal pengeluaran tidak boleh negatif".into());
    }
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let exp_date = input.expense_date.unwrap_or_else(|| now.clone());

    conn.execute(
        "INSERT INTO DirectExpense (
            id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
            paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
         ) VALUES (?1,?2,?3,?4,?5,?6,0,?6,'UNPAID',?7,?8,0,?9,?10,?11,?11)",
        params![
            id,
            input.expense_number.trim(),
            exp_date,
            input.title.trim(),
            input.category.trim(),
            input.amount,
            input.payee,
            input.purchaser_name,
            input.notes,
            input.project_id,
            now,
        ],
    )
    .map_err(|e| format!("Gagal mencatat pengeluaran: {e}"))?;

    log_activity_and_seal(
        &conn,
        "RECORD_EXPENSE",
        &format!("Pengeluaran {} ({}) dicatat", input.expense_number.trim(), input.title.trim()),
        Some("DirectExpense"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    Ok(DirectExpense {
        id,
        expense_number: input.expense_number.trim().to_string(),
        expense_date: exp_date,
        title: input.title.trim().to_string(),
        category: input.category.trim().to_string(),
        amount: input.amount,
        paid_amount: 0,
        remaining_payment: input.amount,
        payment_status: "UNPAID".to_string(),
        payee: input.payee,
        purchaser_name: input.purchaser_name,
        is_deleted: false,
        notes: input.notes,
        project_id: input.project_id,
        created_at: now.clone(),
        updated_at: now,
        payments: Vec::new(),
        documents: Vec::new(),
    })
}

#[tauri::command]
pub fn delete_expense(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let now = now_iso();
    conn.execute(
        "UPDATE DirectExpense SET isDeleted = 1, updatedAt = ?1 WHERE id = ?2",
        params![now, id],
    )
    .map_err(|e| format!("Gagal menghapus pengeluaran: {e}"))?;
    log_activity_and_seal(&conn, "DELETE_EXPENSE", "Pengeluaran langsung dihapus", Some("DirectExpense"), Some(&id), None, Some(&actor));
    Ok(())
}
