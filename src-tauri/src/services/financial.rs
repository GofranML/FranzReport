use rusqlite::{params, Connection};
use std::collections::BTreeMap;

use crate::db::{get_opt_datetime, get_req_datetime};
use crate::models::{
    ActivityLog, BudgetAlert, CategoryBudgetAnalysis, DirectExpense, MasterSummaryMetrics,
    Payment, PurchaseOrder, RecentActivityResponse,
};

fn format_idr(val: i64) -> String {
    let abs = val.abs();
    let s = abs.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if val < 0 {
        format!("-Rp{formatted}")
    } else {
        format!("Rp{formatted}")
    }
}

pub fn get_summary_metrics(
    conn: &Connection,
    project_id: Option<&str>,
) -> Result<MasterSummaryMetrics, String> {
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let mut total_budget: i64 = match pid {
        Some(p) => conn
            .query_row(
                "SELECT COALESCE(SUM(allocatedAmount), 0) FROM Budget WHERE projectId = ?1",
                params![p],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?,
        None => conn
            .query_row(
                "SELECT COALESCE(SUM(allocatedAmount), 0) FROM Budget",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?,
    };

    if total_budget == 0 {
        if let Some(p) = pid {
            if let Ok(target) = conn.query_row(
                "SELECT targetBudget FROM Project WHERE id = ?1",
                params![p],
                |r| r.get::<_, i64>(0),
            ) {
                if target > 0 {
                    total_budget = target;
                }
            }
        }
    }

    let (po_expenses, total_purchase_orders): (i64, i64) = match pid {
        Some(p) => conn
            .query_row(
                "SELECT COALESCE(SUM(orderTotal), 0), COUNT(*) FROM PurchaseOrder
                 WHERE isDeleted = 0 AND purchaseStatus != 'CANCELLED' AND projectId = ?1",
                params![p],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|e| e.to_string())?,
        None => conn
            .query_row(
                "SELECT COALESCE(SUM(orderTotal), 0), COUNT(*) FROM PurchaseOrder
                 WHERE isDeleted = 0 AND purchaseStatus != 'CANCELLED'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|e| e.to_string())?,
    };

    let (direct_expenses, total_direct_expenses): (i64, i64) = match pid {
        Some(p) => conn
            .query_row(
                "SELECT COALESCE(SUM(amount), 0), COUNT(*) FROM DirectExpense
                 WHERE isDeleted = 0 AND projectId = ?1",
                params![p],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|e| e.to_string())?,
        None => conn
            .query_row(
                "SELECT COALESCE(SUM(amount), 0), COUNT(*) FROM DirectExpense
                 WHERE isDeleted = 0",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|e| e.to_string())?,
    };

    let total_realized_expenses = po_expenses + direct_expenses;

    let total_cash_outflow: i64 = match pid {
        Some(p) => conn
            .query_row(
                "SELECT COALESCE(SUM(p.amount), 0)
                 FROM Payment p
                 LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
                 LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
                 WHERE p.status = 'ACTIVE'
                   AND (
                     (po.id IS NOT NULL AND po.isDeleted = 0 AND po.purchaseStatus != 'CANCELLED' AND po.projectId = ?1)
                     OR
                     (de.id IS NOT NULL AND de.isDeleted = 0 AND de.projectId = ?1)
                   )",
                params![p],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?,
        None => conn
            .query_row(
                "SELECT COALESCE(SUM(p.amount), 0)
                 FROM Payment p
                 LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
                 LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
                 WHERE p.status = 'ACTIVE'
                   AND (
                     (po.id IS NOT NULL AND po.isDeleted = 0 AND po.purchaseStatus != 'CANCELLED')
                     OR
                     (de.id IS NOT NULL AND de.isDeleted = 0)
                   )",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?,
    };

    let outstanding_liabilities = total_realized_expenses - total_cash_outflow;
    let remaining_budget = total_budget - total_realized_expenses;
    let budget_utilization_rate = if total_budget > 0 {
        ((total_realized_expenses as f64 / total_budget as f64) * 10000.0).round() / 100.0
    } else {
        0.0
    };

    let total_income: i64 = match pid {
        Some(p) => conn
            .query_row(
                "SELECT COALESCE(SUM(amount), 0) FROM Income WHERE isDeleted = 0 AND projectId = ?1",
                params![p],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?,
        None => conn
            .query_row(
                "SELECT COALESCE(SUM(amount), 0) FROM Income WHERE isDeleted = 0",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?,
    };

    let available_cash_balance = total_income - total_cash_outflow;

    Ok(MasterSummaryMetrics {
        total_budget,
        total_realized_expenses,
        total_cash_outflow,
        outstanding_liabilities,
        remaining_budget,
        budget_utilization_rate,
        total_income,
        available_cash_balance,
        total_purchase_orders,
        total_direct_expenses,
    })
}

pub fn get_category_budget_analysis(
    conn: &Connection,
    project_id: Option<&str>,
) -> Result<Vec<CategoryBudgetAnalysis>, String> {
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let mut budgets: Vec<(String, String, i64)> = Vec::new();
    match pid {
        Some(p) => {
            let mut stmt = conn
                .prepare("SELECT id, category, allocatedAmount FROM Budget WHERE projectId = ?1 ORDER BY category ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![p], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map_err(|e| e.to_string())?;
            for row in rows.flatten() {
                budgets.push(row);
            }
        }
        None => {
            let mut stmt = conn
                .prepare("SELECT id, category, allocatedAmount FROM Budget ORDER BY category ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .map_err(|e| e.to_string())?;
            for row in rows.flatten() {
                budgets.push(row);
            }
        }
    }

    let mut realized_map: BTreeMap<String, i64> = BTreeMap::new();

    match pid {
        Some(p) => {
            let mut stmt = conn
                .prepare(
                    "SELECT pi.category, COALESCE(SUM(pi.allocatedTotal), 0)
                     FROM PurchaseItem pi
                     JOIN PurchaseOrder po ON pi.orderId = po.id
                     WHERE po.isDeleted = 0 AND po.purchaseStatus != 'CANCELLED' AND po.projectId = ?1
                     GROUP BY pi.category",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![p], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
                .map_err(|e| e.to_string())?;
            for (cat, amt) in rows.flatten() {
                *realized_map.entry(cat).or_insert(0) += amt;
            }

            let mut stmt2 = conn
                .prepare(
                    "SELECT category, COALESCE(SUM(amount), 0)
                     FROM DirectExpense
                     WHERE isDeleted = 0 AND projectId = ?1
                     GROUP BY category",
                )
                .map_err(|e| e.to_string())?;
            let rows2 = stmt2
                .query_map(params![p], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
                .map_err(|e| e.to_string())?;
            for (cat, amt) in rows2.flatten() {
                *realized_map.entry(cat).or_insert(0) += amt;
            }
        }
        None => {
            let mut stmt = conn
                .prepare(
                    "SELECT pi.category, COALESCE(SUM(pi.allocatedTotal), 0)
                     FROM PurchaseItem pi
                     JOIN PurchaseOrder po ON pi.orderId = po.id
                     WHERE po.isDeleted = 0 AND po.purchaseStatus != 'CANCELLED'
                     GROUP BY pi.category",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
                .map_err(|e| e.to_string())?;
            for (cat, amt) in rows.flatten() {
                *realized_map.entry(cat).or_insert(0) += amt;
            }

            let mut stmt2 = conn
                .prepare(
                    "SELECT category, COALESCE(SUM(amount), 0)
                     FROM DirectExpense
                     WHERE isDeleted = 0
                     GROUP BY category",
                )
                .map_err(|e| e.to_string())?;
            let rows2 = stmt2
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
                .map_err(|e| e.to_string())?;
            for (cat, amt) in rows2.flatten() {
                *realized_map.entry(cat).or_insert(0) += amt;
            }
        }
    }

    let result = budgets
        .into_iter()
        .map(|(id, category, allocated)| {
            let realized = *realized_map.get(&category).unwrap_or(&0);
            let remaining = allocated - realized;
            let util_rate = if allocated > 0 {
                ((realized as f64 / allocated as f64) * 10000.0).round() / 10000.0
            } else {
                0.0
            };
            let status = if util_rate > 1.0 {
                "OVER_BUDGET"
            } else if util_rate >= 0.9 {
                "CRITICAL"
            } else if util_rate >= 0.75 {
                "ATTENTION"
            } else {
                "NORMAL"
            }
            .to_string();

            CategoryBudgetAnalysis {
                id,
                category,
                allocated_amount: allocated,
                realized_amount: realized,
                remaining_amount: remaining,
                utilization_rate: util_rate,
                status,
            }
        })
        .collect();

    Ok(result)
}

pub fn get_alerts(conn: &Connection, project_id: Option<&str>) -> Result<Vec<BudgetAlert>, String> {
    let summary = get_summary_metrics(conn, project_id)?;
    let categories = get_category_budget_analysis(conn, project_id)?;
    let mut alerts = Vec::new();

    if summary.total_budget > 0 {
        if summary.budget_utilization_rate > 100.0 {
            alerts.push(BudgetAlert {
                level: "DANGER".into(),
                title: "Batas Total Anggaran Terlampaui!".into(),
                message: format!(
                    "Total belanja ({}) melebihi plafon {}. Defisit anggaran: {}.",
                    format_idr(summary.total_realized_expenses),
                    format_idr(summary.total_budget),
                    format_idr(summary.remaining_budget.abs())
                ),
            });
        } else if summary.budget_utilization_rate >= 90.0 {
            alerts.push(BudgetAlert {
                level: "CRITICAL".into(),
                title: "Utilisasi Anggaran Kritis".into(),
                message: format!(
                    "Penggunaan anggaran telah mencapai {:.1}%. Sisa plafon: {}.",
                    summary.budget_utilization_rate,
                    format_idr(summary.remaining_budget)
                ),
            });
        } else if summary.budget_utilization_rate >= 75.0 {
            alerts.push(BudgetAlert {
                level: "WARNING".into(),
                title: "Perhatian Penggunaan Anggaran".into(),
                message: format!(
                    "Penggunaan anggaran telah melampaui 75% ({:.1}%).",
                    summary.budget_utilization_rate
                ),
            });
        }
    }

    if summary.available_cash_balance < 0 {
        alerts.push(BudgetAlert {
            level: "WARNING".into(),
            title: "Defisit Kas Operasional Sementara".into(),
            message: format!(
                "Saldo kas riil saat ini adalah {}. Menunjukkan dana talangan sementara sebelum pencairan dana.",
                format_idr(summary.available_cash_balance)
            ),
        });
    }

    if summary.outstanding_liabilities > 0 {
        alerts.push(BudgetAlert {
            level: "WARNING".into(),
            title: "Kewajiban Pembayaran Belum Lunas".into(),
            message: format!(
                "Terdapat tagihan belum dibayar sebesar {}.",
                format_idr(summary.outstanding_liabilities)
            ),
        });
    }

    for cat in categories {
        if cat.status == "OVER_BUDGET" {
            alerts.push(BudgetAlert {
                level: "DANGER".into(),
                title: format!("Kategori {} Melebihi Anggaran!", cat.category),
                message: format!(
                    "Belanja {} ({}) melebihi alokasi {}.",
                    cat.category,
                    format_idr(cat.realized_amount),
                    format_idr(cat.allocated_amount)
                ),
            });
        } else if cat.status == "CRITICAL" {
            alerts.push(BudgetAlert {
                level: "CRITICAL".into(),
                title: format!("Kategori {} Mendekati Batas", cat.category),
                message: format!(
                    "Utilisasi kategori ini sudah {:.1}%. Sisa: {}.",
                    cat.utilization_rate * 100.0,
                    format_idr(cat.remaining_amount)
                ),
            });
        }
    }

    Ok(alerts)
}

pub fn get_recent_activity(
    conn: &Connection,
    project_id: Option<&str>,
) -> Result<RecentActivityResponse, String> {
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");

    let mut recent_pos = Vec::new();
    let po_sql = if pid.is_some() {
        "SELECT id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
                serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
                isDeleted, productUrl, notes, projectId, createdAt, updatedAt
         FROM PurchaseOrder WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC LIMIT 5"
    } else {
        "SELECT id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
                serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
                isDeleted, productUrl, notes, projectId, createdAt, updatedAt
         FROM PurchaseOrder WHERE isDeleted = 0 ORDER BY createdAt DESC LIMIT 5"
    };
    let mut stmt = conn.prepare(po_sql).map_err(|e| e.to_string())?;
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
    if let Some(p) = pid {
        for po in stmt.query_map(params![p], map_po).map_err(|e| e.to_string())?.flatten() {
            recent_pos.push(po);
        }
    } else {
        for po in stmt.query_map([], map_po).map_err(|e| e.to_string())?.flatten() {
            recent_pos.push(po);
        }
    }

    let mut recent_expenses = Vec::new();
    let exp_sql = if pid.is_some() {
        "SELECT id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
         FROM DirectExpense WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC LIMIT 5"
    } else {
        "SELECT id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
         FROM DirectExpense WHERE isDeleted = 0 ORDER BY createdAt DESC LIMIT 5"
    };
    let mut stmt_exp = conn.prepare(exp_sql).map_err(|e| e.to_string())?;
    let map_exp = |r: &rusqlite::Row<'_>| -> rusqlite::Result<DirectExpense> {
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
    if let Some(p) = pid {
        for exp in stmt_exp.query_map(params![p], map_exp).map_err(|e| e.to_string())?.flatten() {
            recent_expenses.push(exp);
        }
    } else {
        for exp in stmt_exp.query_map([], map_exp).map_err(|e| e.to_string())?.flatten() {
            recent_expenses.push(exp);
        }
    }

    let mut recent_payments = Vec::new();
    let pay_sql = if pid.is_some() {
        "SELECT p.id, p.paymentNumber, p.paymentDate, p.amount, p.paymentMethod, p.referenceNumber, p.paidBy,
                p.status, p.cancellationDate, p.cancellationReason, p.notes, p.createdAt, p.purchaseOrderId, p.directExpenseId,
                COALESCE(po.transactionId, de.expenseNumber || ' - ' || de.title)
         FROM Payment p
         LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
         LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
         WHERE p.status = 'ACTIVE' AND (po.projectId = ?1 OR de.projectId = ?1)
         ORDER BY p.createdAt DESC LIMIT 5"
    } else {
        "SELECT p.id, p.paymentNumber, p.paymentDate, p.amount, p.paymentMethod, p.referenceNumber, p.paidBy,
                p.status, p.cancellationDate, p.cancellationReason, p.notes, p.createdAt, p.purchaseOrderId, p.directExpenseId,
                COALESCE(po.transactionId, de.expenseNumber || ' - ' || de.title)
         FROM Payment p
         LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
         LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
         WHERE p.status = 'ACTIVE'
         ORDER BY p.createdAt DESC LIMIT 5"
    };
    let mut stmt_pay = conn.prepare(pay_sql).map_err(|e| e.to_string())?;
    let map_pay = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Payment> {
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
    if let Some(p) = pid {
        for pay in stmt_pay.query_map(params![p], map_pay).map_err(|e| e.to_string())?.flatten() {
            recent_payments.push(pay);
        }
    } else {
        for pay in stmt_pay.query_map([], map_pay).map_err(|e| e.to_string())?.flatten() {
            recent_payments.push(pay);
        }
    }

    let mut activity_logs = Vec::new();
    let mut stmt_log = conn
        .prepare(
            "SELECT id, actionType, description, entityType, entityId, metadata, actorId, actorName, actorRole, timestamp
             FROM ActivityLog ORDER BY timestamp DESC LIMIT 10",
        )
        .map_err(|e| e.to_string())?;
    let rows_log = stmt_log
        .query_map([], |r| {
            Ok(ActivityLog {
                id: r.get(0)?,
                action_type: r.get(1)?,
                description: r.get(2)?,
                entity_type: r.get(3)?,
                entity_id: r.get(4)?,
                metadata: r.get(5)?,
                actor_id: r.get(6)?,
                actor_name: r.get(7)?,
                actor_role: r.get(8)?,
                timestamp: get_req_datetime(r, 9)?,
            })
        })
        .map_err(|e| e.to_string())?;
    for log in rows_log.flatten() {
        activity_logs.push(log);
    }

    Ok(RecentActivityResponse {
        recent_purchase_orders: recent_pos,
        recent_direct_expenses: recent_expenses,
        recent_payments,
        activity_logs,
    })
}
