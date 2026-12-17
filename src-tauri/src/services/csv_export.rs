use rusqlite::{params, Connection};
use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::db::{get_opt_datetime, get_req_datetime};

pub fn export_csv(
    conn: &Connection,
    entity: &str,
    project_id: Option<&str>,
    output_path: &Path,
) -> Result<usize, String> {
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");
    let mut file = File::create(output_path).map_err(|e| format!("Gagal membuat file CSV: {e}"))?;
    // UTF-8 BOM for Excel compatibility
    file.write_all(&[0xEF, 0xBB, 0xBF])
        .map_err(|e| format!("Gagal menulis BOM CSV: {e}"))?;

    let mut wtr = csv::Writer::from_writer(file);
    let mut count = 0usize;

    match entity {
        "purchases" => {
            wtr.write_record([
                "Transaction ID",
                "Order Date",
                "Purchaser",
                "Marketplace",
                "Seller Store",
                "Product Subtotal",
                "Shipping Cost",
                "Discounts",
                "Service Fee",
                "Order Total",
                "Paid Amount",
                "Remaining Payment",
                "Payment Status",
                "Purchase Status",
            ])
            .map_err(|e| e.to_string())?;

            let sql = if pid.is_some() {
                "SELECT transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                        productSubtotal, shippingCost, (shippingDiscount + voucherDiscount + storeVoucher),
                        serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus
                 FROM PurchaseOrder WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC"
            } else {
                "SELECT transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                        productSubtotal, shippingCost, (shippingDiscount + voucherDiscount + storeVoucher),
                        serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus
                 FROM PurchaseOrder WHERE isDeleted = 0 ORDER BY createdAt DESC"
            };
            let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
            let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Vec<String>> {
                Ok(vec![
                    r.get::<_, String>(0)?,
                    get_opt_datetime(r, 1)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    r.get::<_, i64>(5)?.to_string(),
                    r.get::<_, i64>(6)?.to_string(),
                    r.get::<_, i64>(7)?.to_string(),
                    r.get::<_, i64>(8)?.to_string(),
                    r.get::<_, i64>(9)?.to_string(),
                    r.get::<_, i64>(10)?.to_string(),
                    r.get::<_, i64>(11)?.to_string(),
                    r.get::<_, String>(12)?,
                    r.get::<_, String>(13)?,
                ])
            };
            if let Some(p) = pid {
                for rec in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
                    wtr.write_record(&rec).map_err(|e| e.to_string())?;
                    count += 1;
                }
            } else {
                for rec in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
                    wtr.write_record(&rec).map_err(|e| e.to_string())?;
                    count += 1;
                }
            }
        }
        "expenses" => {
            wtr.write_record([
                "Expense Number",
                "Expense Date",
                "Title",
                "Category",
                "Amount",
                "Paid Amount",
                "Remaining Payment",
                "Payment Status",
                "Payee",
                "Purchaser",
            ])
            .map_err(|e| e.to_string())?;

            let sql = if pid.is_some() {
                "SELECT expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                        paymentStatus, payee, purchaserName
                 FROM DirectExpense WHERE isDeleted = 0 AND projectId = ?1 ORDER BY expenseDate DESC"
            } else {
                "SELECT expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                        paymentStatus, payee, purchaserName
                 FROM DirectExpense WHERE isDeleted = 0 ORDER BY expenseDate DESC"
            };
            let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
            let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Vec<String>> {
                Ok(vec![
                    r.get::<_, String>(0)?,
                    get_req_datetime(r, 1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?.to_string(),
                    r.get::<_, i64>(5)?.to_string(),
                    r.get::<_, i64>(6)?.to_string(),
                    r.get::<_, String>(7)?,
                    r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                    r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                ])
            };
            if let Some(p) = pid {
                for rec in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
                    wtr.write_record(&rec).map_err(|e| e.to_string())?;
                    count += 1;
                }
            } else {
                for rec in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
                    wtr.write_record(&rec).map_err(|e| e.to_string())?;
                    count += 1;
                }
            }
        }
        "payments" => {
            wtr.write_record([
                "Payment Number",
                "Payment Date",
                "Amount",
                "Method",
                "Reference",
                "Paid By",
                "Status",
                "Target",
                "Cancellation Reason",
            ])
            .map_err(|e| e.to_string())?;
            let mut stmt = conn
                .prepare(
                    "SELECT p.paymentNumber, p.paymentDate, p.amount, p.paymentMethod, p.referenceNumber,
                            p.paidBy, p.status, COALESCE(po.transactionId, de.expenseNumber, ''),
                            p.cancellationReason
                     FROM Payment p
                     LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
                     LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
                     ORDER BY p.createdAt DESC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(vec![
                        r.get::<_, String>(0)?,
                        get_opt_datetime(r, 1)?.unwrap_or_default(),
                        r.get::<_, i64>(2)?.to_string(),
                        r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                        r.get::<_, String>(6)?,
                        r.get::<_, String>(7)?,
                        r.get::<_, Option<String>>(8)?.unwrap_or_default(),
                    ])
                })
                .map_err(|e| e.to_string())?;
            for rec in rows.flatten() {
                wtr.write_record(&rec).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
        "incomes" => {
            wtr.write_record([
                "Income ID",
                "Date",
                "Contributor",
                "Source Type",
                "Amount",
                "Payment Method",
                "Recipient",
                "Notes",
            ])
            .map_err(|e| e.to_string())?;
            let mut stmt = conn
                .prepare(
                    "SELECT incomeId, date, contributor, sourceType, amount, paymentMethod, recipient, notes
                     FROM Income WHERE isDeleted = 0 ORDER BY date DESC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(vec![
                        r.get::<_, String>(0)?,
                        get_req_datetime(r, 1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, i64>(4)?.to_string(),
                        r.get::<_, String>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                    ])
                })
                .map_err(|e| e.to_string())?;
            for rec in rows.flatten() {
                wtr.write_record(&rec).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
        "budgets" => {
            wtr.write_record(["Category", "Allocated Amount", "Notes"])
                .map_err(|e| e.to_string())?;
            let mut stmt = conn
                .prepare("SELECT category, allocatedAmount, notes FROM Budget ORDER BY category ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(vec![
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?.to_string(),
                        r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    ])
                })
                .map_err(|e| e.to_string())?;
            for rec in rows.flatten() {
                wtr.write_record(&rec).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
        "components" => {
            wtr.write_record([
                "PO Number",
                "Product Name",
                "Category",
                "Quantity",
                "Unit Price",
                "Subtotal",
                "Allocated Total",
            ])
            .map_err(|e| e.to_string())?;
            let mut stmt = conn
                .prepare(
                    "SELECT po.transactionId, pi.productName, pi.category, pi.quantity, pi.unitPrice, pi.subtotal, pi.allocatedTotal
                     FROM PurchaseItem pi
                     JOIN PurchaseOrder po ON pi.orderId = po.id
                     WHERE po.isDeleted = 0
                     ORDER BY po.createdAt DESC",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok(vec![
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?.to_string(),
                        r.get::<_, i64>(4)?.to_string(),
                        r.get::<_, i64>(5)?.to_string(),
                        r.get::<_, i64>(6)?.to_string(),
                    ])
                })
                .map_err(|e| e.to_string())?;
            for rec in rows.flatten() {
                wtr.write_record(&rec).map_err(|e| e.to_string())?;
                count += 1;
            }
        }
        _ => return Err(format!("Entitas ekspor CSV tidak dikenal: {entity}")),
    }

    wtr.flush().map_err(|e| e.to_string())?;
    Ok(count)
}
