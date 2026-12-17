use rusqlite::params;
use tauri::State;
use uuid::Uuid;

use crate::db::{get_opt_datetime, get_req_datetime, log_activity_and_seal, require_session, now_iso, AppState};
use crate::models::{Document, Payment, PurchaseInput, PurchaseItem, PurchaseItemInput, PurchaseOrder};
use crate::services::allocation::allocate_order_total;

fn load_po_children(
    conn: &rusqlite::Connection,
    po_id: &str,
) -> Result<(Vec<PurchaseItem>, Vec<Payment>, Vec<Document>), String> {
    let mut stmt_items = conn
        .prepare(
            "SELECT id, orderId, productName, category, quantity, unitPrice, subtotal, allocatedTotal
             FROM PurchaseItem WHERE orderId = ?1",
        )
        .map_err(|e| e.to_string())?;
    let items: Vec<PurchaseItem> = stmt_items
        .query_map(params![po_id], |r| {
            Ok(PurchaseItem {
                id: r.get(0)?,
                order_id: r.get(1)?,
                product_name: r.get(2)?,
                category: r.get(3)?,
                quantity: r.get(4)?,
                unit_price: r.get(5)?,
                subtotal: r.get(6)?,
                allocated_total: r.get(7)?,
                order_transaction_id: None,
                order_date: None,
                purchaser_name: None,
                marketplace: None,
                seller_store_name: None,
                product_url: None,
            })
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let mut stmt_pay = conn
        .prepare(
            "SELECT id, paymentNumber, paymentDate, amount, paymentMethod, referenceNumber, paidBy,
                    status, cancellationDate, cancellationReason, notes, createdAt, purchaseOrderId, directExpenseId
             FROM Payment WHERE purchaseOrderId = ?1 ORDER BY createdAt DESC",
        )
        .map_err(|e| e.to_string())?;
    let payments: Vec<Payment> = stmt_pay
        .query_map(params![po_id], |r| {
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
                target_label: None,
            })
        })
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    let mut stmt_doc = conn
        .prepare(
            "SELECT id, originalName, storedFilename, filePath, fileSize, mimeType, createdAt,
                    orderId, directExpenseId, incomeId, paymentId
             FROM Document WHERE orderId = ?1 ORDER BY createdAt DESC",
        )
        .map_err(|e| e.to_string())?;
    let documents: Vec<Document> = stmt_doc
        .query_map(params![po_id], |r| {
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
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();

    Ok((items, payments, documents))
}

#[tauri::command]
pub fn list_purchases(
    state: State<'_, AppState>,
    project_id: Option<String>,
    search: Option<String>,
    payment_status: Option<String>,
    purchase_status: Option<String>,
) -> Result<Vec<PurchaseOrder>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let sql = if pid.is_some() {
        "SELECT id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
                serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
                isDeleted, productUrl, notes, projectId, createdAt, updatedAt
         FROM PurchaseOrder WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC"
    } else {
        "SELECT id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
                serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
                isDeleted, productUrl, notes, projectId, createdAt, updatedAt
         FROM PurchaseOrder WHERE isDeleted = 0 ORDER BY createdAt DESC"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_po = |r: &rusqlite::Row<'_>| -> rusqlite::Result<PurchaseOrder> {
        Ok(PurchaseOrder {
            id: r.get(0)?,
            transaction_id: r.get(1)?,
            order_date: get_opt_datetime(r, 2)?,
            purchaser_name: r.get(3)?,
            marketplace: r.get(4)?,
            seller_store_name: r.get(5)?,
            product_subtotal: r.get(6)?,
            shipping_cost: r.get(7)?,
            shipping_discount: r.get(8)?,
            voucher_discount: r.get(9)?,
            store_voucher: r.get(10)?,
            service_fee: r.get(11)?,
            order_total: r.get(12)?,
            paid_amount: r.get(13)?,
            remaining_payment: r.get(14)?,
            payment_status: r.get(15)?,
            purchase_status: r.get(16)?,
            is_deleted: r.get::<_, i64>(17)? != 0,
            product_url: r.get(18)?,
            notes: r.get(19)?,
            project_id: r.get(20)?,
            created_at: get_req_datetime(r, 21)?,
            updated_at: get_req_datetime(r, 22)?,
            items: Vec::new(),
            payments: Vec::new(),
            documents: Vec::new(),
        })
    };

    let mut orders: Vec<PurchaseOrder> = if let Some(p) = pid {
        stmt.query_map(params![p], map_po).map_err(|e| e.to_string())?.flatten().collect()
    } else {
        stmt.query_map([], map_po).map_err(|e| e.to_string())?.flatten().collect()
    };

    let q = search.unwrap_or_default().trim().to_lowercase();
    let pay_f = payment_status.filter(|s| !s.is_empty() && *s != "ALL");
    let pur_f = purchase_status.filter(|s| !s.is_empty() && *s != "ALL");

    let mut out = Vec::new();
    for mut po in orders.drain(..) {
        if let Some(ref pf) = pay_f {
            if &po.payment_status != pf {
                continue;
            }
        }
        if let Some(ref psf) = pur_f {
            if &po.purchase_status != psf {
                continue;
            }
        }
        let (items, payments, documents) = load_po_children(&conn, &po.id)?;
        po.items = items;
        po.payments = payments;
        po.documents = documents;

        if !q.is_empty() {
            let matches_po = po.transaction_id.to_lowercase().contains(&q)
                || po.purchaser_name.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || po.seller_store_name.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || po.marketplace.as_deref().unwrap_or("").to_lowercase().contains(&q);
            let matches_item = po.items.iter().any(|i| i.product_name.to_lowercase().contains(&q));
            if !matches_po && !matches_item {
                continue;
            }
        }
        out.push(po);
    }

    Ok(out)
}

#[tauri::command]
pub fn preview_allocation(
    items: Vec<PurchaseItemInput>,
    shipping_cost: i64,
    shipping_discount: i64,
    voucher_discount: i64,
    store_voucher: i64,
    service_fee: i64,
) -> Result<(i64, i64, Vec<i64>), String> {
    let subtotals: Vec<i64> = items.iter().map(|i| i.quantity.max(1) * i.unit_price.max(0)).collect();
    let product_subtotal: i64 = subtotals.iter().sum();
    let order_total = (product_subtotal + shipping_cost + service_fee
        - shipping_discount
        - voucher_discount
        - store_voucher)
        .max(0);
    let allocated = allocate_order_total(&subtotals, order_total);
    Ok((product_subtotal, order_total, allocated))
}

#[tauri::command]
pub fn create_purchase(
    state: State<'_, AppState>,
    input: PurchaseInput,
) -> Result<PurchaseOrder, String> {
    if input.transaction_id.trim().is_empty() {
        return Err("Nomor PO (Transaction ID) wajib diisi".into());
    }
    if input.items.is_empty() {
        return Err("Purchase Order minimal harus memiliki 1 item barang".into());
    }

    let subtotals: Vec<i64> = input
        .items
        .iter()
        .map(|i| i.quantity.max(1) * i.unit_price.max(0))
        .collect();
    let product_subtotal: i64 = subtotals.iter().sum();
    let order_total = (product_subtotal + input.shipping_cost + input.service_fee
        - input.shipping_discount
        - input.voucher_discount
        - input.store_voucher)
        .max(0);
    let allocated = allocate_order_total(&subtotals, order_total);

    let actor = require_session(&state)?;
    let mut conn = state.conn.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let po_id = Uuid::new_v4().to_string();
    let now = now_iso();
    let purchase_status = input.purchase_status.unwrap_or_else(|| "COMPLETED".to_string());

    tx.execute(
        "INSERT INTO PurchaseOrder (
            id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
            productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
            serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
            isDeleted, productUrl, notes, projectId, createdAt, updatedAt
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,0,?13,'UNPAID',?14,0,?15,?16,?17,?18,?18)",
        params![
            po_id,
            input.transaction_id.trim(),
            input.order_date,
            input.purchaser_name,
            input.marketplace,
            input.seller_store_name,
            product_subtotal,
            input.shipping_cost,
            input.shipping_discount,
            input.voucher_discount,
            input.store_voucher,
            input.service_fee,
            order_total,
            purchase_status,
            input.product_url,
            input.notes,
            input.project_id,
            now,
        ],
    )
    .map_err(|e| format!("Gagal menyimpan Purchase Order: {e}"))?;

    let mut created_items = Vec::with_capacity(input.items.len());
    for (idx, item) in input.items.iter().enumerate() {
        let item_id = Uuid::new_v4().to_string();
        let qty = item.quantity.max(1);
        let sub = subtotals[idx];
        let alloc = allocated[idx];
        tx.execute(
            "INSERT INTO PurchaseItem (id, orderId, productName, category, quantity, unitPrice, subtotal, allocatedTotal)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                item_id,
                po_id,
                item.product_name.trim(),
                item.category.trim(),
                qty,
                item.unit_price,
                sub,
                alloc,
            ],
        )
        .map_err(|e| format!("Gagal menyimpan item PO: {e}"))?;

        created_items.push(PurchaseItem {
            id: item_id,
            order_id: po_id.clone(),
            product_name: item.product_name.trim().to_string(),
            category: item.category.trim().to_string(),
            quantity: qty,
            unit_price: item.unit_price,
            subtotal: sub,
            allocated_total: alloc,
            order_transaction_id: Some(input.transaction_id.trim().to_string()),
            order_date: input.order_date.clone(),
            purchaser_name: input.purchaser_name.clone(),
            marketplace: input.marketplace.clone(),
            seller_store_name: input.seller_store_name.clone(),
            product_url: input.product_url.clone(),
        });
    }

    tx.commit().map_err(|e| e.to_string())?;

    log_activity_and_seal(
        &conn,
        "CREATE_PO",
        &format!("Purchase Order {} dibuat dengan total Rp{}", input.transaction_id.trim(), order_total),
        Some("PurchaseOrder"),
        Some(&po_id),
        None,
        Some(&actor),
    )?;

    Ok(PurchaseOrder {
        id: po_id,
        transaction_id: input.transaction_id.trim().to_string(),
        order_date: input.order_date,
        purchaser_name: input.purchaser_name,
        marketplace: input.marketplace,
        seller_store_name: input.seller_store_name,
        product_subtotal,
        shipping_cost: input.shipping_cost,
        shipping_discount: input.shipping_discount,
        voucher_discount: input.voucher_discount,
        store_voucher: input.store_voucher,
        service_fee: input.service_fee,
        order_total,
        paid_amount: 0,
        remaining_payment: order_total,
        payment_status: "UNPAID".to_string(),
        purchase_status,
        is_deleted: false,
        product_url: input.product_url,
        notes: input.notes,
        project_id: input.project_id,
        created_at: now.clone(),
        updated_at: now,
        items: created_items,
        payments: Vec::new(),
        documents: Vec::new(),
    })
}

#[tauri::command]
pub fn delete_purchase(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let now = now_iso();
    conn.execute(
        "UPDATE PurchaseOrder SET isDeleted = 1, updatedAt = ?1 WHERE id = ?2",
        params![now, id],
    )
    .map_err(|e| format!("Gagal menghapus PO: {e}"))?;

    log_activity_and_seal(
        &conn,
        "DELETE_PO",
        "Purchase Order dihapus (soft delete)",
        Some("PurchaseOrder"),
        Some(&id),
        None,
        Some(&actor),
    )?;
    Ok(())
}

#[tauri::command]
pub fn list_purchase_items(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<Vec<PurchaseItem>, String> {
    let actor = require_session(&state)?;
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let sql = if pid.is_some() {
        "SELECT pi.id, pi.orderId, pi.productName, pi.category, pi.quantity, pi.unitPrice, pi.subtotal, pi.allocatedTotal,
                po.transactionId, po.orderDate, po.purchaserName, po.marketplace, po.sellerStoreName, po.productUrl
         FROM PurchaseItem pi
         JOIN PurchaseOrder po ON pi.orderId = po.id
         WHERE po.isDeleted = 0 AND po.projectId = ?1
         ORDER BY po.createdAt DESC"
    } else {
        "SELECT pi.id, pi.orderId, pi.productName, pi.category, pi.quantity, pi.unitPrice, pi.subtotal, pi.allocatedTotal,
                po.transactionId, po.orderDate, po.purchaserName, po.marketplace, po.sellerStoreName, po.productUrl
         FROM PurchaseItem pi
         JOIN PurchaseOrder po ON pi.orderId = po.id
         WHERE po.isDeleted = 0
         ORDER BY po.createdAt DESC"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<PurchaseItem> {
        Ok(PurchaseItem {
            id: r.get(0)?,
            order_id: r.get(1)?,
            product_name: r.get(2)?,
            category: r.get(3)?,
            quantity: r.get(4)?,
            unit_price: r.get(5)?,
            subtotal: r.get(6)?,
            allocated_total: r.get(7)?,
            order_transaction_id: r.get(8)?,
            order_date: get_opt_datetime(r, 9)?,
            purchaser_name: r.get(10)?,
            marketplace: r.get(11)?,
            seller_store_name: r.get(12)?,
            product_url: r.get(13)?,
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
