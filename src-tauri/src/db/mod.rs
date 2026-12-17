use chrono::{DateTime, Utc};
use rusqlite::{params, types::ValueRef, Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

use crate::models::{ImportSummary, SessionUser};
use crate::services::security::{seal_database, sha256_file_hex, verify_database_integrity};

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub db_path: PathBuf,
    pub uploads_dir: PathBuf,
    pub current_user: Mutex<Option<SessionUser>>,
    pub failed_pin_attempts: Mutex<(u32, Option<DateTime<Utc>>)>,
}

pub fn require_session(state: &AppState) -> Result<SessionUser, String> {
    let guard = state
        .current_user
        .lock()
        .map_err(|e| format!("Gagal membaca sesi: {e}"))?;
    guard
        .clone()
        .ok_or_else(|| "Sesi tidak aktif. Silakan login menggunakan PIN terlebih dahulu.".to_string())
}

pub fn require_developer(state: &AppState) -> Result<SessionUser, String> {
    let user = require_session(state)?;
    if user.role != "DEVELOPER" {
        return Err("Akses ditolak: fitur ini khusus untuk akun Developer.".into());
    }
    Ok(user)
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn parse_sqlite_datetime(val: ValueRef<'_>) -> Option<String> {
    match val {
        ValueRef::Null => None,
        ValueRef::Integer(ms) => {
            DateTime::<Utc>::from_timestamp_millis(ms).map(|dt| dt.to_rfc3339())
        }
        ValueRef::Real(ms) => {
            DateTime::<Utc>::from_timestamp_millis(ms as i64).map(|dt| dt.to_rfc3339())
        }
        ValueRef::Text(bytes) => {
            let s = String::from_utf8_lossy(bytes).trim().to_string();
            if s.is_empty() {
                return None;
            }
            if let Ok(ms) = s.parse::<i64>() {
                return DateTime::<Utc>::from_timestamp_millis(ms).map(|dt| dt.to_rfc3339());
            }
            Some(s)
        }
        ValueRef::Blob(_) => None,
    }
}

pub fn get_opt_datetime(row: &rusqlite::Row<'_>, idx: usize) -> rusqlite::Result<Option<String>> {
    let val = row.get_ref(idx)?;
    Ok(parse_sqlite_datetime(val))
}

pub fn get_req_datetime(row: &rusqlite::Row<'_>, idx: usize) -> rusqlite::Result<String> {
    let val = row.get_ref(idx)?;
    Ok(parse_sqlite_datetime(val).unwrap_or_else(now_iso))
}

pub fn init_db(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder database: {e}"))?;
    }

    let conn = Connection::open(db_path).map_err(|e| format!("Gagal membuka SQLite: {e}"))?;
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;
        ",
    )
    .map_err(|e| format!("Gagal mengatur PRAGMA SQLite: {e}"))?;

    create_schema(&conn)?;
    migrate_schema(&conn)?;
    apply_triggers(&conn)?;

    let has_seal: i64 = conn
        .query_row("SELECT COUNT(*) FROM _franz_integrity WHERE id = 1", [], |r| r.get(0))
        .unwrap_or(0);
    if has_seal == 0 {
        seal_database(&conn, None, Some("SYSTEM"))?;
    }

    Ok(conn)
}

fn migrate_schema(conn: &Connection) -> Result<(), String> {
    let mut stmt = conn
        .prepare("PRAGMA table_info(ActivityLog)")
        .map_err(|e| format!("Gagal memeriksa kolom ActivityLog: {e}"))?;
    let cols: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| format!("Gagal membaca kolom ActivityLog: {e}"))?
        .flatten()
        .collect();

    for col in ["actorId", "actorName", "actorRole"] {
        if !cols.iter().any(|c| c == col) {
            conn.execute(&format!("ALTER TABLE ActivityLog ADD COLUMN {col} TEXT"), [])
                .map_err(|e| format!("Gagal migrasi kolom {col}: {e}"))?;
        }
    }
    Ok(())
}

pub fn create_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS Project (
            id TEXT PRIMARY KEY NOT NULL,
            code TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL,
            description TEXT,
            clientName TEXT,
            targetBudget INTEGER NOT NULL DEFAULT 0,
            status TEXT NOT NULL DEFAULT 'ACTIVE',
            startDate TEXT,
            endDate TEXT,
            createdAt TEXT NOT NULL,
            updatedAt TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS Budget (
            id TEXT PRIMARY KEY NOT NULL,
            category TEXT NOT NULL UNIQUE,
            allocatedAmount INTEGER NOT NULL,
            notes TEXT,
            projectId TEXT REFERENCES Project(id) ON DELETE SET NULL,
            createdAt TEXT NOT NULL,
            updatedAt TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS PurchaseOrder (
            id TEXT PRIMARY KEY NOT NULL,
            transactionId TEXT NOT NULL UNIQUE,
            orderDate TEXT,
            purchaserName TEXT,
            marketplace TEXT,
            sellerStoreName TEXT,
            productSubtotal INTEGER NOT NULL,
            shippingCost INTEGER NOT NULL DEFAULT 0,
            shippingDiscount INTEGER NOT NULL DEFAULT 0,
            voucherDiscount INTEGER NOT NULL DEFAULT 0,
            storeVoucher INTEGER NOT NULL DEFAULT 0,
            serviceFee INTEGER NOT NULL DEFAULT 0,
            orderTotal INTEGER NOT NULL,
            paidAmount INTEGER NOT NULL DEFAULT 0,
            remainingPayment INTEGER NOT NULL DEFAULT 0,
            paymentStatus TEXT NOT NULL DEFAULT 'UNPAID',
            purchaseStatus TEXT NOT NULL DEFAULT 'COMPLETED',
            isDeleted INTEGER NOT NULL DEFAULT 0,
            productUrl TEXT,
            notes TEXT,
            projectId TEXT REFERENCES Project(id) ON DELETE SET NULL,
            createdAt TEXT NOT NULL,
            updatedAt TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS PurchaseItem (
            id TEXT PRIMARY KEY NOT NULL,
            orderId TEXT NOT NULL REFERENCES PurchaseOrder(id) ON DELETE CASCADE,
            productName TEXT NOT NULL,
            category TEXT NOT NULL,
            quantity INTEGER NOT NULL DEFAULT 1,
            unitPrice INTEGER NOT NULL,
            subtotal INTEGER NOT NULL,
            allocatedTotal INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS DirectExpense (
            id TEXT PRIMARY KEY NOT NULL,
            expenseNumber TEXT NOT NULL UNIQUE,
            expenseDate TEXT NOT NULL,
            title TEXT NOT NULL,
            category TEXT NOT NULL,
            amount INTEGER NOT NULL,
            paidAmount INTEGER NOT NULL DEFAULT 0,
            remainingPayment INTEGER NOT NULL DEFAULT 0,
            paymentStatus TEXT NOT NULL DEFAULT 'UNPAID',
            payee TEXT,
            purchaserName TEXT,
            isDeleted INTEGER NOT NULL DEFAULT 0,
            notes TEXT,
            projectId TEXT REFERENCES Project(id) ON DELETE SET NULL,
            createdAt TEXT NOT NULL,
            updatedAt TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS Payment (
            id TEXT PRIMARY KEY NOT NULL,
            paymentNumber TEXT NOT NULL UNIQUE,
            paymentDate TEXT,
            amount INTEGER NOT NULL,
            paymentMethod TEXT,
            referenceNumber TEXT,
            paidBy TEXT,
            status TEXT NOT NULL DEFAULT 'ACTIVE',
            cancellationDate TEXT,
            cancellationReason TEXT,
            notes TEXT,
            createdAt TEXT NOT NULL,
            purchaseOrderId TEXT REFERENCES PurchaseOrder(id) ON DELETE RESTRICT,
            directExpenseId TEXT REFERENCES DirectExpense(id) ON DELETE RESTRICT
        );

        CREATE TABLE IF NOT EXISTS Income (
            id TEXT PRIMARY KEY NOT NULL,
            incomeId TEXT NOT NULL UNIQUE,
            date TEXT NOT NULL,
            contributor TEXT NOT NULL,
            sourceType TEXT NOT NULL,
            amount INTEGER NOT NULL,
            paymentMethod TEXT NOT NULL,
            recipient TEXT NOT NULL,
            isDeleted INTEGER NOT NULL DEFAULT 0,
            notes TEXT,
            projectId TEXT REFERENCES Project(id) ON DELETE SET NULL,
            createdAt TEXT NOT NULL,
            updatedAt TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS Document (
            id TEXT PRIMARY KEY NOT NULL,
            originalName TEXT NOT NULL,
            storedFilename TEXT NOT NULL,
            filePath TEXT NOT NULL,
            fileSize INTEGER NOT NULL,
            mimeType TEXT NOT NULL,
            createdAt TEXT NOT NULL,
            orderId TEXT REFERENCES PurchaseOrder(id) ON DELETE SET NULL,
            directExpenseId TEXT REFERENCES DirectExpense(id) ON DELETE SET NULL,
            incomeId TEXT REFERENCES Income(id) ON DELETE SET NULL,
            paymentId TEXT REFERENCES Payment(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS ActivityLog (
            id TEXT PRIMARY KEY NOT NULL,
            actionType TEXT NOT NULL,
            description TEXT NOT NULL,
            entityType TEXT,
            entityId TEXT,
            metadata TEXT,
            actorId TEXT,
            actorName TEXT,
            actorRole TEXT,
            timestamp TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS Account (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            role TEXT NOT NULL CHECK(role IN ('DEVELOPER', 'FINANCE')),
            avatarSeed TEXT NOT NULL,
            pinHash TEXT NOT NULL,
            pinFingerprint TEXT NOT NULL UNIQUE,
            createdAt TEXT NOT NULL,
            updatedAt TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS _franz_integrity (
            id INTEGER PRIMARY KEY CHECK(id = 1),
            schemaVersion TEXT NOT NULL,
            dbId TEXT NOT NULL,
            sealedAt TEXT NOT NULL,
            sealedById TEXT,
            sealedByName TEXT,
            contentHash TEXT NOT NULL,
            hmacSignature TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| format!("Gagal membuat skema database: {e}"))
}

pub fn apply_triggers(conn: &Connection) -> Result<(), String> {
    let triggers = [
        "CREATE TRIGGER IF NOT EXISTS trg_payment_xor_insert
         BEFORE INSERT ON Payment
         BEGIN
           SELECT CASE
             WHEN (NEW.purchaseOrderId IS NOT NULL AND NEW.directExpenseId IS NOT NULL)
               OR (NEW.purchaseOrderId IS NULL AND NEW.directExpenseId IS NULL)
             THEN RAISE(ABORT, 'Payment wajib terhubung ke tepat satu induk: purchaseOrderId ATAU directExpenseId (Exclusive Parent Constraint)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_payment_xor_update
         BEFORE UPDATE ON Payment
         BEGIN
           SELECT CASE
             WHEN (NEW.purchaseOrderId IS NOT NULL AND NEW.directExpenseId IS NOT NULL)
               OR (NEW.purchaseOrderId IS NULL AND NEW.directExpenseId IS NULL)
             THEN RAISE(ABORT, 'Payment wajib terhubung ke tepat satu induk: purchaseOrderId ATAU directExpenseId (Exclusive Parent Constraint)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_payment_amount_positive_insert
         BEFORE INSERT ON Payment
         BEGIN
           SELECT CASE
             WHEN NEW.amount <= 0
             THEN RAISE(ABORT, 'Payment amount wajib lebih besar dari nol (Amount Must Be Positive)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_payment_amount_positive_update
         BEFORE UPDATE ON Payment
         BEGIN
           SELECT CASE
             WHEN NEW.amount <= 0
             THEN RAISE(ABORT, 'Payment amount wajib lebih besar dari nol (Amount Must Be Positive)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_prevent_po_overpayment_insert
         BEFORE INSERT ON Payment
         WHEN NEW.purchaseOrderId IS NOT NULL AND NEW.status = 'ACTIVE'
         BEGIN
           SELECT CASE
             WHEN (
               (SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE purchaseOrderId = NEW.purchaseOrderId AND status = 'ACTIVE') + NEW.amount
             ) > (SELECT orderTotal FROM PurchaseOrder WHERE id = NEW.purchaseOrderId)
             THEN RAISE(ABORT, 'Pembayaran melebihi total tagihan Purchase Order (Overpayment Not Allowed)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_prevent_po_overpayment_update
         BEFORE UPDATE ON Payment
         WHEN NEW.purchaseOrderId IS NOT NULL AND NEW.status = 'ACTIVE'
         BEGIN
           SELECT CASE
             WHEN (
               (SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE purchaseOrderId = NEW.purchaseOrderId AND status = 'ACTIVE' AND id != NEW.id) + NEW.amount
             ) > (SELECT orderTotal FROM PurchaseOrder WHERE id = NEW.purchaseOrderId)
             THEN RAISE(ABORT, 'Pembayaran melebihi total tagihan Purchase Order (Overpayment Not Allowed)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_prevent_de_overpayment_insert
         BEFORE INSERT ON Payment
         WHEN NEW.directExpenseId IS NOT NULL AND NEW.status = 'ACTIVE'
         BEGIN
           SELECT CASE
             WHEN (
               (SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE directExpenseId = NEW.directExpenseId AND status = 'ACTIVE') + NEW.amount
             ) > (SELECT amount FROM DirectExpense WHERE id = NEW.directExpenseId)
             THEN RAISE(ABORT, 'Pembayaran melebihi total tagihan Direct Expense (Overpayment Not Allowed)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_prevent_de_overpayment_update
         BEFORE UPDATE ON Payment
         WHEN NEW.directExpenseId IS NOT NULL AND NEW.status = 'ACTIVE'
         BEGIN
           SELECT CASE
             WHEN (
               (SELECT COALESCE(SUM(amount), 0) FROM Payment WHERE directExpenseId = NEW.directExpenseId AND status = 'ACTIVE' AND id != NEW.id) + NEW.amount
             ) > (SELECT amount FROM DirectExpense WHERE id = NEW.directExpenseId)
             THEN RAISE(ABORT, 'Pembayaran melebihi total tagihan Direct Expense (Overpayment Not Allowed)')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_po_non_negative_insert
         BEFORE INSERT ON PurchaseOrder
         BEGIN
           SELECT CASE
             WHEN NEW.orderTotal < 0 OR NEW.productSubtotal < 0 OR NEW.shippingCost < 0 OR NEW.shippingDiscount < 0 OR NEW.voucherDiscount < 0 OR NEW.storeVoucher < 0 OR NEW.serviceFee < 0
             THEN RAISE(ABORT, 'Nilai transaksi Purchase Order tidak boleh bernilai negatif')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_de_non_negative_insert
         BEFORE INSERT ON DirectExpense
         BEGIN
           SELECT CASE
             WHEN NEW.amount < 0
             THEN RAISE(ABORT, 'Nilai transaksi Direct Expense tidak boleh bernilai negatif')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_activitylog_no_delete
         BEFORE DELETE ON ActivityLog
         BEGIN
           SELECT RAISE(ABORT, 'Log aktivitas bersifat permanen dan tidak boleh dihapus');
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_activitylog_no_update
         BEFORE UPDATE ON ActivityLog
         BEGIN
           SELECT RAISE(ABORT, 'Log aktivitas bersifat permanen dan tidak boleh diubah');
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_single_developer_insert
         BEFORE INSERT ON Account
         WHEN NEW.role = 'DEVELOPER'
         BEGIN
           SELECT CASE
             WHEN (SELECT COUNT(*) FROM Account WHERE role = 'DEVELOPER') >= 1
             THEN RAISE(ABORT, 'Akun Developer hanya diperbolehkan 1 akun')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_single_developer_update
         BEFORE UPDATE ON Account
         WHEN NEW.role = 'DEVELOPER' AND OLD.role != 'DEVELOPER'
         BEGIN
           SELECT CASE
             WHEN (SELECT COUNT(*) FROM Account WHERE role = 'DEVELOPER') >= 1
             THEN RAISE(ABORT, 'Akun Developer hanya diperbolehkan 1 akun')
           END;
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_protect_developer_delete
         BEFORE DELETE ON Account
         WHEN OLD.role = 'DEVELOPER'
         BEGIN
           SELECT RAISE(ABORT, 'Akun Developer tidak boleh dihapus');
         END;",
        "CREATE TRIGGER IF NOT EXISTS trg_immutable_account_name
         BEFORE UPDATE ON Account
         WHEN NEW.name != OLD.name
         BEGIN
           SELECT RAISE(ABORT, 'Nama akun tidak dapat diubah');
         END;",
    ];

    for sql in triggers {
        conn.execute(sql, [])
            .map_err(|e| format!("Gagal menerapkan trigger SQLite: {e}"))?;
    }
    Ok(())
}

pub fn log_activity(
    conn: &Connection,
    action_type: &str,
    description: &str,
    entity_type: Option<&str>,
    entity_id: Option<&str>,
    metadata: Option<&str>,
    actor: Option<&SessionUser>,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO ActivityLog (id, actionType, description, entityType, entityId, metadata, actorId, actorName, actorRole, timestamp)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            Uuid::new_v4().to_string(),
            action_type,
            description,
            entity_type,
            entity_id,
            metadata,
            actor.map(|a| a.id.as_str()),
            actor.map(|a| a.name.as_str()),
            actor.map(|a| a.role.as_str()),
            now_iso(),
        ],
    )
    .map_err(|e| format!("Gagal mencatat log aktivitas: {e}"))?;
    Ok(())
}

pub fn log_activity_and_seal(
    conn: &Connection,
    action_type: &str,
    description: &str,
    entity_type: Option<&str>,
    entity_id: Option<&str>,
    metadata: Option<&str>,
    actor: Option<&SessionUser>,
) -> Result<(), String> {
    log_activity(
        conn,
        action_type,
        description,
        entity_type,
        entity_id,
        metadata,
        actor,
    )?;
    seal_database(
        conn,
        actor.map(|a| a.id.as_str()),
        actor.map(|a| a.name.as_str()),
    )?;
    Ok(())
}

pub fn import_legacy_database(
    conn: &mut Connection,
    source_path: &Path,
    uploads_dir: &Path,
    actor: &SessionUser,
) -> Result<ImportSummary, String> {
    let source_hash = sha256_file_hex(source_path)?;
    let src = Connection::open_with_flags(source_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Gagal membuka database sumber: {e}"))?;

    let tx = conn
        .transaction()
        .map_err(|e| format!("Gagal memulai transaksi impor: {e}"))?;

    let mut summary = ImportSummary {
        projects: 0,
        budgets: 0,
        purchase_orders: 0,
        purchase_items: 0,
        direct_expenses: 0,
        payments: 0,
        incomes: 0,
        documents: 0,
        activity_logs: 0,
    };

    // 1. Projects
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, code, name, description, clientName, targetBudget, status, startDate, endDate, createdAt, updatedAt FROM Project",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, String>(6)?,
                    get_opt_datetime(r, 7)?,
                    get_opt_datetime(r, 8)?,
                    get_req_datetime(r, 9)?,
                    get_req_datetime(r, 10)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel Project: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO Project (id, code, name, description, clientName, targetBudget, status, startDate, endDate, createdAt, updatedAt)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![item.0, item.1, item.2, item.3, item.4, item.5, item.6, item.7, item.8, item.9, item.10],
            ).map_err(|e| e.to_string())?;
            summary.projects += changed;
        }
    }

    // 2. Budgets
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, category, allocatedAmount, notes, projectId, createdAt, updatedAt FROM Budget",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    get_req_datetime(r, 5)?,
                    get_req_datetime(r, 6)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel Budget: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO Budget (id, category, allocatedAmount, notes, projectId, createdAt, updatedAt)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![item.0, item.1, item.2, item.3, item.4, item.5, item.6],
            ).map_err(|e| e.to_string())?;
            summary.budgets += changed;
        }
    }

    // 3. PurchaseOrders
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
                serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
                isDeleted, productUrl, notes, projectId, createdAt, updatedAt
         FROM PurchaseOrder",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    get_opt_datetime(r, 2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, i64>(9)?,
                    r.get::<_, i64>(10)?,
                    r.get::<_, i64>(11)?,
                    r.get::<_, i64>(12)?,
                    r.get::<_, i64>(13)?,
                    r.get::<_, i64>(14)?,
                    r.get::<_, String>(15)?,
                    r.get::<_, String>(16)?,
                    r.get::<_, i64>(17)?,
                    r.get::<_, Option<String>>(18)?,
                    r.get::<_, Option<String>>(19)?,
                    r.get::<_, Option<String>>(20)?,
                    get_req_datetime(r, 21)?,
                    get_req_datetime(r, 22)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel PurchaseOrder: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO PurchaseOrder (
                    id, transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                    productSubtotal, shippingCost, shippingDiscount, voucherDiscount, storeVoucher,
                    serviceFee, orderTotal, paidAmount, remainingPayment, paymentStatus, purchaseStatus,
                    isDeleted, productUrl, notes, projectId, createdAt, updatedAt
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
                params![
                    item.0, item.1, item.2, item.3, item.4, item.5, item.6, item.7, item.8,
                    item.9, item.10, item.11, item.12, item.13, item.14, item.15, item.16,
                    item.17, item.18, item.19, item.20, item.21, item.22
                ],
            ).map_err(|e| e.to_string())?;
            summary.purchase_orders += changed;
        }
    }

    // 4. PurchaseItems
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, orderId, productName, category, quantity, unitPrice, subtotal, allocatedTotal FROM PurchaseItem",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel PurchaseItem: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO PurchaseItem (id, orderId, productName, category, quantity, unitPrice, subtotal, allocatedTotal)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![item.0, item.1, item.2, item.3, item.4, item.5, item.6, item.7],
            ).map_err(|e| e.to_string())?;
            summary.purchase_items += changed;
        }
    }

    // 5. DirectExpenses
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
         FROM DirectExpense",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    get_req_datetime(r, 2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    r.get::<_, i64>(11)?,
                    r.get::<_, Option<String>>(12)?,
                    r.get::<_, Option<String>>(13)?,
                    get_req_datetime(r, 14)?,
                    get_req_datetime(r, 15)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel DirectExpense: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO DirectExpense (
                    id, expenseNumber, expenseDate, title, category, amount, paidAmount, remainingPayment,
                    paymentStatus, payee, purchaserName, isDeleted, notes, projectId, createdAt, updatedAt
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
                params![
                    item.0, item.1, item.2, item.3, item.4, item.5, item.6, item.7,
                    item.8, item.9, item.10, item.11, item.12, item.13, item.14, item.15
                ],
            ).map_err(|e| e.to_string())?;
            summary.direct_expenses += changed;
        }
    }

    // 6. Payments
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, paymentNumber, paymentDate, amount, paymentMethod, referenceNumber, paidBy,
                status, cancellationDate, cancellationReason, notes, createdAt, purchaseOrderId, directExpenseId
         FROM Payment",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    get_opt_datetime(r, 2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, String>(7)?,
                    get_opt_datetime(r, 8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    get_req_datetime(r, 11)?,
                    r.get::<_, Option<String>>(12)?,
                    r.get::<_, Option<String>>(13)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel Payment: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO Payment (
                    id, paymentNumber, paymentDate, amount, paymentMethod, referenceNumber, paidBy,
                    status, cancellationDate, cancellationReason, notes, createdAt, purchaseOrderId, directExpenseId
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                params![
                    item.0, item.1, item.2, item.3, item.4, item.5, item.6,
                    item.7, item.8, item.9, item.10, item.11, item.12, item.13
                ],
            ).map_err(|e| e.to_string())?;
            summary.payments += changed;
        }
    }

    // 7. Incomes
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, incomeId, date, contributor, sourceType, amount, paymentMethod, recipient,
                isDeleted, notes, projectId, createdAt, updatedAt
         FROM Income",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    get_req_datetime(r, 2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    get_req_datetime(r, 11)?,
                    get_req_datetime(r, 12)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel Income: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO Income (
                    id, incomeId, date, contributor, sourceType, amount, paymentMethod, recipient,
                    isDeleted, notes, projectId, createdAt, updatedAt
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![
                    item.0, item.1, item.2, item.3, item.4, item.5, item.6,
                    item.7, item.8, item.9, item.10, item.11, item.12
                ],
            ).map_err(|e| e.to_string())?;
            summary.incomes += changed;
        }
    }

    // 8. Documents
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, originalName, storedFilename, filePath, fileSize, mimeType, createdAt,
                orderId, directExpenseId, incomeId, paymentId
         FROM Document",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, String>(5)?,
                    get_req_datetime(r, 6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel Document: {e}"))?;
        for item in rows.flatten() {
            let mut target_file_path = item.3.clone();
            if let Some(src_parent) = source_path.parent() {
                let candidate_dirs = [
                    src_parent.join("uploads"),
                    src_parent.join("../uploads"),
                    src_parent.join("../backend/uploads"),
                ];
                for dir in candidate_dirs {
                    let candidate = dir.join(&item.2);
                    if candidate.exists() {
                        let dest = uploads_dir.join(&item.2);
                        if !dest.exists() {
                            let _ = std::fs::copy(&candidate, &dest);
                        }
                        target_file_path = dest.to_string_lossy().to_string();
                        break;
                    }
                }
            }
            let changed = tx.execute(
                "INSERT OR IGNORE INTO Document (
                    id, originalName, storedFilename, filePath, fileSize, mimeType, createdAt,
                    orderId, directExpenseId, incomeId, paymentId
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                params![
                    item.0, item.1, item.2, target_file_path, item.4, item.5, item.6,
                    item.7, item.8, item.9, item.10
                ],
            ).map_err(|e| e.to_string())?;
            summary.documents += changed;
        }
    }

    // 9. ActivityLogs
    if let Ok(mut stmt) = src.prepare(
        "SELECT id, actionType, description, entityType, entityId, metadata, timestamp FROM ActivityLog",
    ) {
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    get_req_datetime(r, 6)?,
                ))
            })
            .map_err(|e| format!("Gagal membaca tabel ActivityLog: {e}"))?;
        for item in rows.flatten() {
            let changed = tx.execute(
                "INSERT OR IGNORE INTO ActivityLog (id, actionType, description, entityType, entityId, metadata, timestamp)
                 VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![item.0, item.1, item.2, item.3, item.4, item.5, item.6],
            ).map_err(|e| e.to_string())?;
            summary.activity_logs += changed;
        }
    }

    tx.commit()
        .map_err(|e| format!("Gagal commit transaksi impor: {e}"))?;

    let meta_json = serde_json::json!({
        "sourcePath": source_path.to_string_lossy(),
        "sourceSha256": source_hash,
    })
    .to_string();

    log_activity_and_seal(
        conn,
        "LEGACY_MIGRATION",
        &format!(
            "Migrasi database lama berhasil: {} proyek, {} PO, {} pengeluaran, {} pembayaran, {} pemasukan, {} dokumen",
            summary.projects, summary.purchase_orders, summary.direct_expenses, summary.payments, summary.incomes, summary.documents
        ),
        Some("Database"),
        None,
        Some(&meta_json),
        Some(actor),
    )?;

    Ok(summary)
}

pub fn restore_signed_database(
    conn: &mut Connection,
    source_path: &Path,
    actor: &SessionUser,
) -> Result<ImportSummary, String> {
    let filename = source_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown.db".to_string());

    let src = match Connection::open_with_flags(source_path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(c) => c,
        Err(e) => {
            let reason = format!("File bukan SQLite valid: {e}");
            let _ = log_activity_and_seal(
                conn,
                "SECURITY_TAMPERED_DB_UPLOAD",
                &format!("Percobaan upload database tidak valid ({filename}) oleh {}", actor.name),
                Some("Security"),
                None,
                Some(&reason),
                Some(actor),
            );
            return Err(format!(
                "Upload ditolak! File database tidak valid atau rusak ({reason}). Percobaan ini telah dicatat pada Log Aktivitas atas nama {}.",
                actor.name
            ));
        }
    };

    let integrity_info = match verify_database_integrity(&src) {
        Ok(info) => info,
        Err(reason) => {
            let _ = log_activity_and_seal(
                conn,
                "SECURITY_TAMPERED_DB_UPLOAD",
                &format!("PERINGATAN KEAMANAN: {} mencoba mengunggah database palsu/dimodifikasi ({filename})", actor.name),
                Some("Security"),
                None,
                Some(&reason),
                Some(actor),
            );
            return Err(format!(
                "Upload ditolak! Database palsu atau telah dimodifikasi secara paksa ({reason}). Percobaan ini telah dicatat pada Log Aktivitas atas nama {}.",
                actor.name
            ));
        }
    };

    // Valid signed database — merge/restore business data into active DB while preserving accounts & audit trail
    drop(src);
    let summary = import_legacy_database(conn, source_path, Path::new(""), actor)?;
    let meta_json = serde_json::json!({
        "sourceDbId": integrity_info.db_id,
        "contentHash": integrity_info.content_hash,
        "sealedAt": integrity_info.sealed_at,
    })
    .to_string();

    log_activity_and_seal(
        conn,
        "RESTORE_DATABASE",
        &format!("Pemulihan database terverifikasi ({filename}) oleh {}", actor.name),
        Some("Database"),
        Some(&integrity_info.db_id),
        Some(&meta_json),
        Some(actor),
    )?;

    Ok(summary)
}
