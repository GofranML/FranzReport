use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_opt_datetime, get_req_datetime, log_activity_and_seal, require_session, now_iso, AppState};
use crate::models::{Payment, RecordPaymentInput};

#[tauri::command]
pub fn list_payments(
    state: State<'_, AppState>,
    project_id: Option<String>,
    status: Option<String>,
) -> Result<Vec<Payment>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");
    let st = status.filter(|s| !s.is_empty() && *s != "ALL");

    let sql = if pid.is_some() {
        "SELECT p.id, p.paymentNumber, p.paymentDate, p.amount, p.paymentMethod, p.referenceNumber, p.paidBy,
                p.status, p.cancellationDate, p.cancellationReason, p.notes, p.createdAt,
                p.purchaseOrderId, p.directExpenseId,
                COALESCE(po.transactionId, de.expenseNumber || ' - ' || de.title)
         FROM Payment p
         LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
         LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
         WHERE (po.projectId = ?1 OR de.projectId = ?1)
         ORDER BY p.createdAt DESC"
    } else {
        "SELECT p.id, p.paymentNumber, p.paymentDate, p.amount, p.paymentMethod, p.referenceNumber, p.paidBy,
                p.status, p.cancellationDate, p.cancellationReason, p.notes, p.createdAt,
                p.purchaseOrderId, p.directExpenseId,
                COALESCE(po.transactionId, de.expenseNumber || ' - ' || de.title)
         FROM Payment p
         LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
         LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
         ORDER BY p.createdAt DESC"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Payment> {
        Ok(Payment {
            id: r.get(0)?,
            payment_number: r.get(1)?,
            payment_date: get_opt_datetime(r, 2)?,
            amount: r.get(3)?,
            payment_method: r.get(4)?,
            reference_number: r.get(5)?,
            paid_by: r.get(6)?,
            status: r.get(7)?,
            cancellation_date: get_opt_datetime(r, 8)?,
            cancellation_reason: r.get(9)?,
            notes: r.get(10)?,
            created_at: get_req_datetime(r, 11)?,
            purchase_order_id: r.get(12)?,
            direct_expense_id: r.get(13)?,
            target_label: r.get(14)?,
        })
    };

    let rows: Vec<Payment> = if let Some(p) = pid {
        stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten().collect()
    } else {
        stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten().collect()
    };

    let out = match st {
        Some(s) => rows.into_iter().filter(|p| p.status == s).collect(),
        None => rows,
    };
    Ok(out)
}

#[tauri::command]
pub fn record_payment(
    state: State<'_, AppState>,
    input: RecordPaymentInput,
) -> Result<Payment, String> {
    if input.payment_number.trim().is_empty() {
        return Err("Nomor Pembayaran wajib diisi".into());
    }
    if input.amount <= 0 {
        return Err("Nominal pembayaran harus lebih besar dari 0".into());
    }
    if input.purchase_order_id.is_none() && input.direct_expense_id.is_none() {
        return Err("Pembayaran wajib terhubung ke Purchase Order atau Direct Expense".into());
    }
    if input.purchase_order_id.is_some() && input.direct_expense_id.is_some() {
        return Err("Pembayaran tidak boleh terhubung ke dua induk sekaligus".into());
    }

    let actor = require_session(&state)?;
    let mut conn = state.conn.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let pay_id = Uuid::new_v4().to_string();
    let now = now_iso();
    let mut target_label = None;

    if let Some(ref po_id) = input.purchase_order_id {
        let (tx_id, order_total, is_deleted, purchase_status): (String, i64, i64, String) = tx
            .query_row(
                "SELECT transactionId, orderTotal, isDeleted, purchaseStatus FROM PurchaseOrder WHERE id = ?1",
                params![po_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|_| "Purchase Order tidak ditemukan".to_string())?;

        if is_deleted != 0 || purchase_status == "CANCELLED" {
            return Err("Tidak dapat membayar Purchase Order yang dibatalkan atau dihapus".into());
        }

        let existing_paid: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE purchaseOrderId = ?1 AND status = 'ACTIVE'",
                params![po_id],
                |r| r.get(0),
            )
            .unwrap_or(0);

        if existing_paid + input.amount > order_total {
            return Err(format!(
                "Pembayaran melebihi sisa tagihan PO (Sisa: Rp{})",
                order_total - existing_paid
            ));
        }

        tx.execute(
            "INSERT INTO Payment (
                id, paymentNumber, paymentDate, amount, paymentMethod, referenceNumber, paidBy,
                status, notes, createdAt, purchaseOrderId, directExpenseId
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,'ACTIVE',?8,?9,?10,NULL)",
            params![
                pay_id,
                input.payment_number.trim(),
                input.payment_date,
                input.amount,
                input.payment_method,
                input.reference_number,
                input.paid_by,
                input.notes,
                now,
                po_id,
            ],
        )
        .map_err(|e| format!("Gagal mencatat pembayaran: {e}"))?;

        let new_paid = existing_paid + input.amount;
        let new_rem = order_total - new_paid;
        let new_status = if new_rem <= 0 {
            "PAID"
        } else if new_paid > 0 {
            "PARTIAL"
        } else {
            "UNPAID"
        };

        tx.execute(
            "UPDATE PurchaseOrder SET paidAmount = ?1, remainingPayment = ?2, paymentStatus = ?3, updatedAt = ?4 WHERE id = ?5",
            params![new_paid, new_rem, new_status, now, po_id],
        )
        .map_err(|e| e.to_string())?;

        target_label = Some(tx_id.clone());
        log_activity_and_seal(
            &tx,
            "RECORD_PAYMENT",
            &format!("Pembayaran {} sebesar Rp{} untuk PO {}", input.payment_number.trim(), input.amount, tx_id),
            Some("Payment"),
            Some(&pay_id),
        None,
            Some(&actor),
        )?;
    } else if let Some(ref de_id) = input.direct_expense_id {
        let (exp_num, title, amount, is_deleted): (String, String, i64, i64) = tx
            .query_row(
                "SELECT expenseNumber, title, amount, isDeleted FROM DirectExpense WHERE id = ?1",
                params![de_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .map_err(|_| "Direct Expense tidak ditemukan".to_string())?;

        if is_deleted != 0 {
            return Err("Tidak dapat membayar Direct Expense yang dihapus".into());
        }

        let existing_paid: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE directExpenseId = ?1 AND status = 'ACTIVE'",
                params![de_id],
                |r| r.get(0),
            )
            .unwrap_or(0);

        if existing_paid + input.amount > amount {
            return Err(format!(
                "Pembayaran melebihi sisa tagihan (Sisa: Rp{})",
                amount - existing_paid
            ));
        }

        tx.execute(
            "INSERT INTO Payment (
                id, paymentNumber, paymentDate, amount, paymentMethod, referenceNumber, paidBy,
                status, notes, createdAt, purchaseOrderId, directExpenseId
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,'ACTIVE',?8,?9,NULL,?10)",
            params![
                pay_id,
                input.payment_number.trim(),
                input.payment_date,
                input.amount,
                input.payment_method,
                input.reference_number,
                input.paid_by,
                input.notes,
                now,
                de_id,
            ],
        )
        .map_err(|e| format!("Gagal mencatat pembayaran: {e}"))?;

        let new_paid = existing_paid + input.amount;
        let new_rem = amount - new_paid;
        let new_status = if new_rem <= 0 {
            "PAID"
        } else if new_paid > 0 {
            "PARTIAL"
        } else {
            "UNPAID"
        };

        tx.execute(
            "UPDATE DirectExpense SET paidAmount = ?1, remainingPayment = ?2, paymentStatus = ?3, updatedAt = ?4 WHERE id = ?5",
            params![new_paid, new_rem, new_status, now, de_id],
        )
        .map_err(|e| e.to_string())?;

        let label = format!("{exp_num} - {title}");
        target_label = Some(label.clone());
        log_activity_and_seal(
            &tx,
            "RECORD_PAYMENT",
            &format!("Pembayaran {} sebesar Rp{} untuk {}", input.payment_number.trim(), input.amount, label),
            Some("Payment"),
            Some(&pay_id),
        None,
            Some(&actor),
        )?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(Payment {
        id: pay_id,
        payment_number: input.payment_number.trim().to_string(),
        payment_date: input.payment_date,
        amount: input.amount,
        payment_method: input.payment_method,
        reference_number: input.reference_number,
        paid_by: input.paid_by,
        status: "ACTIVE".to_string(),
        cancellation_date: None,
        cancellation_reason: None,
        notes: input.notes,
        created_at: now,
        purchase_order_id: input.purchase_order_id,
        direct_expense_id: input.direct_expense_id,
        target_label,
    })
}

#[tauri::command]
pub fn cancel_payment(
    state: State<'_, AppState>,
    id: String,
    reason: String,
) -> Result<(), String> {
    if reason.trim().is_empty() {
        return Err("Alasan pembatalan pembayaran wajib diisi untuk jejak audit".into());
    }
    let actor = require_session(&state)?;
    let mut conn = state.conn.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let now = now_iso();

    let (pay_num, status, po_id, de_id): (String, String, Option<String>, Option<String>) = tx
        .query_row(
            "SELECT paymentNumber, status, purchaseOrderId, directExpenseId FROM Payment WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .map_err(|_| "Pembayaran tidak ditemukan".to_string())?;

    if status == "CANCELLED" {
        return Err("Pembayaran ini sudah berstatus CANCELLED".into());
    }

    tx.execute(
        "UPDATE Payment SET status = 'CANCELLED', cancellationDate = ?1, cancellationReason = ?2 WHERE id = ?3",
        params![now, reason.trim(), id],
    )
    .map_err(|e| e.to_string())?;

    if let Some(ref pid) = po_id {
        let total: i64 = tx
            .query_row("SELECT orderTotal FROM PurchaseOrder WHERE id = ?1", params![pid], |r| r.get(0))
            .unwrap_or(0);
        let paid: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE purchaseOrderId = ?1 AND status = 'ACTIVE'",
                params![pid],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let rem = total - paid;
        let pstat = if rem <= 0 { "PAID" } else if paid > 0 { "PARTIAL" } else { "UNPAID" };
        tx.execute(
            "UPDATE PurchaseOrder SET paidAmount = ?1, remainingPayment = ?2, paymentStatus = ?3, updatedAt = ?4 WHERE id = ?5",
            params![paid, rem, pstat, now, pid],
        )
        .map_err(|e| e.to_string())?;
    } else if let Some(ref did) = de_id {
        let total: i64 = tx
            .query_row("SELECT amount FROM DirectExpense WHERE id = ?1", params![did], |r| r.get(0))
            .unwrap_or(0);
        let paid: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE directExpenseId = ?1 AND status = 'ACTIVE'",
                params![did],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let rem = total - paid;
        let pstat = if rem <= 0 { "PAID" } else if paid > 0 { "PARTIAL" } else { "UNPAID" };
        tx.execute(
            "UPDATE DirectExpense SET paidAmount = ?1, remainingPayment = ?2, paymentStatus = ?3, updatedAt = ?4 WHERE id = ?5",
            params![paid, rem, pstat, now, did],
        )
        .map_err(|e| e.to_string())?;
    }

    log_activity_and_seal(
        &tx,
        "CANCEL_PAYMENT",
        &format!("Pembayaran {pay_num} dibatalkan. Alasan: {}", reason.trim()),
        Some("Payment"),
        Some(&id),
        None,
        Some(&actor),
    )?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}
