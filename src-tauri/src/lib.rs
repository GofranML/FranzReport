pub mod commands;
pub mod db;
pub mod models;
pub mod services;

use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Gagal mendapatkan app_data_dir: {e}"))?;
            let db_path = app_data_dir.join("financial.db");
            let uploads_dir = app_data_dir.join("uploads");
            std::fs::create_dir_all(&uploads_dir)?;

            let conn = db::init_db(&db_path)?;
            app.manage(db::AppState {
                conn: Mutex::new(conn),
                db_path,
                uploads_dir,
                current_user: Mutex::new(None),
                failed_pin_attempts: Mutex::new((0, None)),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::dashboard::get_dashboard_summary,
            commands::dashboard::get_budget_analysis,
            commands::dashboard::get_dashboard_alerts,
            commands::dashboard::get_recent_activity,
            commands::projects::list_projects,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::delete_project,
            commands::budgets::list_budgets,
            commands::budgets::create_budget,
            commands::budgets::update_budget,
            commands::budgets::delete_budget,
            commands::purchases::list_purchases,
            commands::purchases::preview_allocation,
            commands::purchases::create_purchase,
            commands::purchases::delete_purchase,
            commands::purchases::list_purchase_items,
            commands::expenses::list_expenses,
            commands::expenses::create_expense,
            commands::expenses::delete_expense,
            commands::payments::list_payments,
            commands::payments::record_payment,
            commands::payments::cancel_payment,
            commands::incomes::list_incomes,
            commands::incomes::create_income,
            commands::incomes::delete_income,
            commands::documents::list_documents,
            commands::documents::attach_document,
            commands::documents::read_document_base64,
            commands::documents::delete_document,
            commands::reports::export_excel_report,
            commands::reports::export_pdf_report,
            commands::reports::export_csv_report,
            commands::reports::import_legacy_database,
            commands::reports::restore_signed_database,
            commands::reports::backup_database,
            commands::reports::get_db_info,
            commands::activity::list_activity_logs,
            commands::auth::get_auth_status,
            commands::auth::register_first_developer,
            commands::auth::login_with_pin,
            commands::auth::logout,
            commands::auth::change_my_pin,
            commands::auth::list_accounts,
            commands::auth::create_finance_account,
            commands::auth::delete_account,
            commands::updater::check_for_update,
            commands::updater::install_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running FranzReport");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::{allocation::allocate_order_total, excel::generate_excel_workbook};

    #[test]
    fn test_hare_niemeyer_exact_sum() {
        let subtotals = vec![33333, 33333, 33334];
        let order_total = 105001;
        let alloc = allocate_order_total(&subtotals, order_total);
        assert_eq!(alloc.iter().sum::<i64>(), order_total);

        let zero_subs = vec![0, 0, 0];
        let alloc_zero = allocate_order_total(&zero_subs, 100);
        assert_eq!(alloc_zero.iter().sum::<i64>(), 100);
    }

    #[test]
    fn test_sqlite_triggers_and_excel() {
        let temp_dir = std::env::temp_dir().join(format!("franz_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let db_path = temp_dir.join("test.db");
        let conn = db::init_db(&db_path).unwrap();

        // Insert a PO with orderTotal = 100000
        conn.execute(
            "INSERT INTO PurchaseOrder (id, transactionId, productSubtotal, orderTotal, remainingPayment, createdAt, updatedAt)
             VALUES ('po1', 'PO-001', 100000, 100000, 100000, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        ).unwrap();

        // Overpayment trigger must reject 150000
        let overpay = conn.execute(
            "INSERT INTO Payment (id, paymentNumber, amount, status, createdAt, purchaseOrderId)
             VALUES ('p1', 'PAY-1', 150000, 'ACTIVE', '2026-01-01T00:00:00Z', 'po1')",
            [],
        );
        assert!(overpay.is_err());

        // XOR trigger must reject payment with no parent
        let no_parent = conn.execute(
            "INSERT INTO Payment (id, paymentNumber, amount, status, createdAt)
             VALUES ('p2', 'PAY-2', 50000, 'ACTIVE', '2026-01-01T00:00:00Z')",
            [],
        );
        assert!(no_parent.is_err());

        // Generate 10-sheet protected Excel + encrypted watermarked PDF
        let actor = crate::models::SessionUser {
            id: "dev-1".to_string(),
            name: "Franz Dev".to_string(),
            role: "DEVELOPER".to_string(),
            avatar_seed: "FRANZ".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        };
        let seal_hash = crate::services::security::seal_database(&conn, Some(&actor.id), Some(&actor.name)).unwrap();

        let xlsx_path = temp_dir.join("report.xlsx");
        generate_excel_workbook(&conn, None, &xlsx_path, &actor, &seal_hash).unwrap();
        assert!(xlsx_path.exists());
        assert!(std::fs::metadata(&xlsx_path).unwrap().len() > 1000);

        let pdf_path = temp_dir.join("report.pdf");
        crate::services::pdf::generate_pdf_report(&conn, None, &pdf_path, &actor, &seal_hash).unwrap();
        assert!(pdf_path.exists());
        let pdf_bytes = std::fs::read(&pdf_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
        let pdf_str = String::from_utf8_lossy(&pdf_bytes);
        assert!(pdf_str.contains("/Encrypt"));
        assert!(pdf_str.contains("/Info"));

        // Verify ActivityLog cannot be deleted or updated
        conn.execute(
            "INSERT INTO ActivityLog (id, actionType, description, timestamp) VALUES ('log1', 'TEST', 'test', '2026-01-01T00:00:00Z')",
            [],
        ).unwrap();
        assert!(conn.execute("DELETE FROM ActivityLog WHERE id = 'log1'", []).is_err());
        assert!(conn.execute("UPDATE ActivityLog SET description = 'hacked' WHERE id = 'log1'", []).is_err());

        // Verify tamper detection: modifying a row without re-sealing must fail integrity check
        crate::services::security::seal_database(&conn, Some(&actor.id), Some(&actor.name)).unwrap();
        assert!(crate::services::security::verify_database_integrity(&conn).is_ok());
        conn.execute("UPDATE PurchaseOrder SET orderTotal = 999999 WHERE id = 'po1'", []).unwrap();
        assert!(crate::services::security::verify_database_integrity(&conn).is_err());

        // Verify PIN hashing & Account triggers
        let (h, fp) = crate::services::security::hash_pin("1234").unwrap();
        assert!(crate::services::security::verify_pin("1234", &h));
        assert!(!crate::services::security::verify_pin("9999", &h));
        conn.execute(
            "INSERT INTO Account (id, name, role, avatarSeed, pinHash, pinFingerprint, createdAt, updatedAt)
             VALUES ('a1', 'Franz', 'DEVELOPER', 'FRANZ', ?1, ?2, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            rusqlite::params![h, fp],
        ).unwrap();
        // Second developer must fail
        let (h2, fp2) = crate::services::security::hash_pin("5678").unwrap();
        assert!(conn.execute(
            "INSERT INTO Account (id, name, role, avatarSeed, pinHash, pinFingerprint, createdAt, updatedAt)
             VALUES ('a2', 'Other', 'DEVELOPER', 'OTHER', ?1, ?2, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            rusqlite::params![h2, fp2],
        ).is_err());
        // Changing Account name must fail
        assert!(conn.execute("UPDATE Account SET name = 'Hacker' WHERE id = 'a1'", []).is_err());
        // Deleting Developer must fail
        assert!(conn.execute("DELETE FROM Account WHERE id = 'a1'", []).is_err());

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_updater_semver_comparison() {
        use crate::commands::updater::{is_newer_version, parse_semver};
        assert_eq!(parse_semver("v2.1.0"), (2, 1, 0));
        assert_eq!(parse_semver("2.0.1"), (2, 0, 1));
        assert!(is_newer_version("v2.1.0", "2.0.1"));
        assert!(is_newer_version("2.0.2", "2.0.1"));
        assert!(!is_newer_version("2.0.1", "2.0.1"));
        assert!(!is_newer_version("2.0.0", "2.0.1"));
    }
}
