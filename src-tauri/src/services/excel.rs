use chrono::Local;
use rusqlite::{params, Connection};
use rust_xlsxwriter::{Color, DocProperties, Format, FormatAlign, FormatBorder, Workbook, Worksheet};
use std::collections::BTreeMap;
use std::path::Path;

use crate::db::{get_opt_datetime, get_req_datetime};
use crate::models::SessionUser;
use crate::services::financial::{get_category_budget_analysis, get_summary_metrics};
use crate::services::security::sha256_hex;

struct Styles {
    title: Format,
    subtitle: Format,
    header: Format,
    row: Format,
    row_zebra: Format,
    row_bold: Format,
    currency: Format,
    currency_zebra: Format,
    currency_total: Format,
    percent: Format,
    percent_zebra: Format,
    int_fmt: Format,
    int_zebra: Format,
    total_label: Format,
    kpi_label: Format,
    kpi_val: Format,
}

impl Styles {
    fn new() -> Self {
        let navy_dark = Color::RGB(0x101828);
        let zebra_bg = Color::RGB(0xF8FAFC);
        let total_bg = Color::RGB(0xE2E8F0);
        let slate_border = Color::RGB(0xCBD5E1);
        let kpi_bg = Color::RGB(0xEFF6FF);

        let title = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(14)
            .set_bold()
            .set_font_color(navy_dark)
            .set_align(FormatAlign::VerticalCenter);

        let subtitle = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(9.5)
            .set_italic()
            .set_font_color(Color::RGB(0x64748B))
            .set_align(FormatAlign::VerticalCenter);

        let header = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(9.5)
            .set_bold()
            .set_font_color(Color::White)
            .set_background_color(navy_dark)
            .set_border(FormatBorder::Thin)
            .set_border_color(slate_border)
            .set_align(FormatAlign::Center)
            .set_align(FormatAlign::VerticalCenter);

        let row = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(9)
            .set_font_color(Color::RGB(0x1E293B))
            .set_border(FormatBorder::Thin)
            .set_border_color(slate_border)
            .set_align(FormatAlign::VerticalCenter);

        let row_zebra = row.clone().set_background_color(zebra_bg);

        let row_bold = row.clone().set_bold();

        let curr_fmt = "\"Rp\"#,##0;[Red]-\"Rp\"#,##0;\"Rp\"0";
        let currency = row.clone().set_num_format(curr_fmt);
        let currency_zebra = row_zebra.clone().set_num_format(curr_fmt);
        let currency_total = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(9.5)
            .set_bold()
            .set_font_color(navy_dark)
            .set_background_color(total_bg)
            .set_border_top(FormatBorder::Thin)
            .set_border_bottom(FormatBorder::Double)
            .set_border_left(FormatBorder::Thin)
            .set_border_right(FormatBorder::Thin)
            .set_border_color(slate_border)
            .set_num_format(curr_fmt);

        let percent = row.clone().set_num_format("0.00%");
        let percent_zebra = row_zebra.clone().set_num_format("0.00%");

        let int_fmt = row.clone().set_num_format("#,##0");
        let int_zebra = row_zebra.clone().set_num_format("#,##0");

        let total_label = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(9.5)
            .set_bold()
            .set_font_color(navy_dark)
            .set_background_color(total_bg)
            .set_border_top(FormatBorder::Thin)
            .set_border_bottom(FormatBorder::Double)
            .set_border_left(FormatBorder::Thin)
            .set_border_right(FormatBorder::Thin)
            .set_border_color(slate_border);

        let kpi_label = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(8.5)
            .set_bold()
            .set_font_color(Color::RGB(0x475569))
            .set_background_color(kpi_bg)
            .set_border(FormatBorder::Thin)
            .set_border_color(slate_border);

        let kpi_val = Format::new()
            .set_font_name("Segoe UI")
            .set_font_size(12)
            .set_bold()
            .set_font_color(navy_dark)
            .set_background_color(kpi_bg)
            .set_border(FormatBorder::Thin)
            .set_border_color(slate_border)
            .set_num_format(curr_fmt);

        Self {
            title,
            subtitle,
            header,
            row,
            row_zebra,
            row_bold,
            currency,
            currency_zebra,
            currency_total,
            percent,
            percent_zebra,
            int_fmt,
            int_zebra,
            total_label,
            kpi_label,
            kpi_val,
        }
    }
}

fn short_date(s: Option<String>) -> String {
    match s {
        Some(v) if v.len() >= 10 => v[..10].to_string(),
        Some(v) if !v.is_empty() => v,
        _ => "Belum dicatat".to_string(),
    }
}

fn apply_title(ws: &mut Worksheet, title: &str, subtitle: &str, max_col: u16, styles: &Styles) -> Result<(), String> {
    ws.merge_range(0, 0, 0, max_col, title, &styles.title)
        .map_err(|e| e.to_string())?;
    ws.set_row_height(0, 24.0).map_err(|e| e.to_string())?;
    ws.merge_range(1, 0, 1, max_col, subtitle, &styles.subtitle)
        .map_err(|e| e.to_string())?;
    ws.set_row_height(1, 18.0).map_err(|e| e.to_string())?;
    Ok(())
}

fn write_headers(ws: &mut Worksheet, row: u32, headers: &[&str], styles: &Styles) -> Result<(), String> {
    ws.set_row_height(row, 22.0).map_err(|e| e.to_string())?;
    for (col, h) in headers.iter().enumerate() {
        ws.write_string_with_format(row, col as u16, *h, &styles.header)
            .map_err(|e| e.to_string())?;
    }
    ws.set_freeze_panes(row + 1, 0).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn generate_excel_workbook(
    conn: &Connection,
    project_id: Option<&str>,
    output_path: &Path,
    actor: &SessionUser,
    db_seal_hash: &str,
) -> Result<(), String> {
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");
    let styles = Styles::new();
    let mut wb = Workbook::new();
    let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let scope_label = match pid {
        Some(p) => conn
            .query_row("SELECT code || ' - ' || name FROM Project WHERE id = ?1", params![p], |r| {
                r.get::<_, String>(0)
            })
            .unwrap_or_else(|_| p.to_string()),
        None => "Semua Proyek (Portofolio Gabungan)".to_string(),
    };

    // ---------------------------------------------------------
    // SHEET 1: 1_Ringkasan_Eksekutif
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("1_Ringkasan_Eksekutif").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "FRANZREPORT — RINGKASAN EKSEKUTIF KEUANGAN",
            &format!("Lingkup: {scope_label} | Dicetak: {generated_at}"),
            5,
            &styles,
        )?;
        let summary = get_summary_metrics(conn, pid)?;

        let kpis: [(&str, i64); 8] = [
            ("Total Pagu Anggaran", summary.total_budget),
            ("Total Realisasi Belanja", summary.total_realized_expenses),
            ("Sisa Pagu Anggaran", summary.remaining_budget),
            ("Total Kas Masuk (Income)", summary.total_income),
            ("Total Arus Kas Keluar (Paid)", summary.total_cash_outflow),
            ("Sisa Kewajiban Bayar (Hutang)", summary.outstanding_liabilities),
            ("Saldo Kas Riil Tersedia", summary.available_cash_balance),
            ("Utilisasi Anggaran (%)", summary.budget_utilization_rate.round() as i64),
        ];

        write_headers(ws, 3, &["Indikator Keuangan Utama", "Nilai", "Keterangan"], &styles)?;
        for (i, (label, val)) in kpis.iter().enumerate() {
            let r = 4 + i as u32;
            ws.write_string_with_format(r, 0, *label, &styles.kpi_label).map_err(|e| e.to_string())?;
            if i == 7 {
                ws.write_number_with_format(r, 1, summary.budget_utilization_rate / 100.0, &styles.percent)
                    .map_err(|e| e.to_string())?;
            } else {
                ws.write_number_with_format(r, 1, *val as f64, &styles.kpi_val).map_err(|e| e.to_string())?;
            }
            let note = match i {
                0 => "Total alokasi pagu kategori / target proyek",
                1 => "Akumulasi Purchase Order aktif + Direct Expense",
                2 => "Total Pagu dikurangi Realisasi Belanja",
                3 => "Total dana masuk (termin, hibah, modal)",
                4 => "Total pembayaran berstatus ACTIVE",
                5 => "Realisasi Belanja dikurangi Kas Keluar",
                6 => "Total Kas Masuk dikurangi Kas Keluar",
                _ => "Persentase penyerapan anggaran",
            };
            ws.write_string_with_format(r, 2, note, &styles.row).map_err(|e| e.to_string())?;
        }
        ws.set_column_width(0, 34.0).map_err(|e| e.to_string())?;
        ws.set_column_width(1, 24.0).map_err(|e| e.to_string())?;
        ws.set_column_width(2, 46.0).map_err(|e| e.to_string())?;
    }

    // ---------------------------------------------------------
    // SHEET 2: 2_Alokasi_Anggaran
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("2_Alokasi_Anggaran").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "ALOKASI & REALISASI ANGGARAN PER KATEGORI",
            &format!("Lingkup: {scope_label}"),
            5,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["Kategori", "Pagu Anggaran", "Realisasi Belanja", "Sisa Anggaran", "Utilisasi", "Status"],
            &styles,
        )?;
        let cats = get_category_budget_analysis(conn, pid)?;
        let start_row = 4u32;
        for (idx, c) in cats.iter().enumerate() {
            let r = start_row + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };
            let pf = if zebra { &styles.percent_zebra } else { &styles.percent };

            ws.write_string_with_format(r, 0, &c.category, rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 1, c.allocated_amount as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 2, c.realized_amount as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 3, c.remaining_amount as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 4, c.utilization_rate, pf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 5, &c.status, rf).map_err(|e| e.to_string())?;
        }
        let total_row = start_row + cats.len() as u32;
        ws.write_string_with_format(total_row, 0, "TOTAL", &styles.total_label).map_err(|e| e.to_string())?;
        if !cats.is_empty() {
            ws.write_formula_with_format(total_row, 1, format!("=SUM(B5:B{total_row})").as_str(), &styles.currency_total).map_err(|e| e.to_string())?;
            ws.write_formula_with_format(total_row, 2, format!("=SUM(C5:C{total_row})").as_str(), &styles.currency_total).map_err(|e| e.to_string())?;
            ws.write_formula_with_format(total_row, 3, format!("=SUM(D5:D{total_row})").as_str(), &styles.currency_total).map_err(|e| e.to_string())?;
        }
        ws.set_column_width(0, 28.0).map_err(|e| e.to_string())?;
        for col in 1..=4 {
            ws.set_column_width(col, 20.0).map_err(|e| e.to_string())?;
        }
        ws.set_column_width(5, 16.0).map_err(|e| e.to_string())?;
    }

    // ---------------------------------------------------------
    // SHEET 3: 3_Purchase_Orders
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("3_Purchase_Orders").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "MASTER PURCHASE ORDERS (PO)",
            &format!("Lingkup: {scope_label}"),
            11,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &[
                "No. PO",
                "Tanggal",
                "Pembeli",
                "Marketplace",
                "Toko / Vendor",
                "Subtotal Produk",
                "Ongkir",
                "Diskon",
                "Total Tagihan",
                "Dibayar",
                "Sisa Tagihan",
                "Status Bayar",
            ],
            &styles,
        )?;

        let sql = if pid.is_some() {
            "SELECT transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                    productSubtotal, shippingCost, (shippingDiscount + voucherDiscount + storeVoucher),
                    orderTotal, paidAmount, remainingPayment, paymentStatus
             FROM PurchaseOrder WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC"
        } else {
            "SELECT transactionId, orderDate, purchaserName, marketplace, sellerStoreName,
                    productSubtotal, shippingCost, (shippingDiscount + voucherDiscount + storeVoucher),
                    orderTotal, paidAmount, remainingPayment, paymentStatus
             FROM PurchaseOrder WHERE isDeleted = 0 ORDER BY createdAt DESC"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows_data = Vec::new();
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, String>(0)?,
                get_opt_datetime(r, 1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, i64>(8)?,
                r.get::<_, i64>(9)?,
                r.get::<_, i64>(10)?,
                r.get::<_, String>(11)?,
            ))
        };
        if let Some(p) = pid {
            for item in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        } else {
            for item in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        }

        let start_row = 4u32;
        for (idx, item) in rows_data.iter().enumerate() {
            let r = start_row + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };

            ws.write_string_with_format(r, 0, &item.0, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, short_date(item.1.clone()), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 2, item.2.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 3, item.3.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 4, item.4.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 5, item.5 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 6, item.6 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 7, item.7 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 8, item.8 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 9, item.9 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 10, item.10 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 11, &item.11, rf).map_err(|e| e.to_string())?;
        }
        let total_row = start_row + rows_data.len() as u32;
        ws.write_string_with_format(total_row, 0, "TOTAL", &styles.total_label).map_err(|e| e.to_string())?;
        if !rows_data.is_empty() {
            for (col, letter) in [(5, "F"), (6, "G"), (7, "H"), (8, "I"), (9, "J"), (10, "K")] {
                ws.write_formula_with_format(
                    total_row,
                    col,
                    format!("=SUM({letter}5:{letter}{total_row})").as_str(),
                    &styles.currency_total,
                )
                .map_err(|e| e.to_string())?;
            }
        }
        for col in 0..=11 {
            ws.set_column_width(col, 18.0).map_err(|e| e.to_string())?;
        }
    }

    // ---------------------------------------------------------
    // SHEET 4: 4_Katalog_Komponen
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("4_Katalog_Komponen").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "KATALOG KOMPONEN & ALOKASI HARE-NIEMEYER",
            &format!("Lingkup: {scope_label}"),
            6,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["No. PO", "Nama Komponen", "Kategori", "Qty", "Harga Satuan", "Subtotal", "Alokasi Final"],
            &styles,
        )?;
        let sql = if pid.is_some() {
            "SELECT po.transactionId, pi.productName, pi.category, pi.quantity, pi.unitPrice, pi.subtotal, pi.allocatedTotal
             FROM PurchaseItem pi
             JOIN PurchaseOrder po ON pi.orderId = po.id
             WHERE po.isDeleted = 0 AND po.projectId = ?1
             ORDER BY po.createdAt DESC"
        } else {
            "SELECT po.transactionId, pi.productName, pi.category, pi.quantity, pi.unitPrice, pi.subtotal, pi.allocatedTotal
             FROM PurchaseItem pi
             JOIN PurchaseOrder po ON pi.orderId = po.id
             WHERE po.isDeleted = 0
             ORDER BY po.createdAt DESC"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows_data = Vec::new();
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
            ))
        };
        if let Some(p) = pid {
            for item in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        } else {
            for item in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        }
        for (idx, item) in rows_data.iter().enumerate() {
            let r = 4 + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };
            let inf = if zebra { &styles.int_zebra } else { &styles.int_fmt };

            ws.write_string_with_format(r, 0, &item.0, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, &item.1, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 2, &item.2, rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 3, item.3 as f64, inf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 4, item.4 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 5, item.5 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 6, item.6 as f64, cf).map_err(|e| e.to_string())?;
        }
        ws.set_column_width(0, 16.0).map_err(|e| e.to_string())?;
        ws.set_column_width(1, 36.0).map_err(|e| e.to_string())?;
        ws.set_column_width(2, 22.0).map_err(|e| e.to_string())?;
        ws.set_column_width(3, 10.0).map_err(|e| e.to_string())?;
        ws.set_column_width(4, 18.0).map_err(|e| e.to_string())?;
        ws.set_column_width(5, 18.0).map_err(|e| e.to_string())?;
        ws.set_column_width(6, 18.0).map_err(|e| e.to_string())?;
    }

    // ---------------------------------------------------------
    // SHEET 5: 5_Pengeluaran_Non_PO
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("5_Pengeluaran_Non_PO").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "PENGELUARAN LANGSUNG (NON-PO)",
            &format!("Lingkup: {scope_label}"),
            8,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["No. Pengeluaran", "Tanggal", "Judul / Deskripsi", "Kategori", "Penerima", "Total", "Dibayar", "Sisa", "Status"],
            &styles,
        )?;
        let sql = if pid.is_some() {
            "SELECT expenseNumber, expenseDate, title, category, payee, amount, paidAmount, remainingPayment, paymentStatus
             FROM DirectExpense WHERE isDeleted = 0 AND projectId = ?1 ORDER BY expenseDate DESC"
        } else {
            "SELECT expenseNumber, expenseDate, title, category, payee, amount, paidAmount, remainingPayment, paymentStatus
             FROM DirectExpense WHERE isDeleted = 0 ORDER BY expenseDate DESC"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows_data = Vec::new();
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, String>(0)?,
                get_req_datetime(r, 1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, i64>(5)?,
                r.get::<_, i64>(6)?,
                r.get::<_, i64>(7)?,
                r.get::<_, String>(8)?,
            ))
        };
        if let Some(p) = pid {
            for item in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        } else {
            for item in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        }
        for (idx, item) in rows_data.iter().enumerate() {
            let r = 4 + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };

            ws.write_string_with_format(r, 0, &item.0, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, short_date(Some(item.1.clone())), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 2, &item.2, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 3, &item.3, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 4, item.4.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 5, item.5 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 6, item.6 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 7, item.7 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 8, &item.8, rf).map_err(|e| e.to_string())?;
        }
        for col in 0..=8 {
            ws.set_column_width(col, 20.0).map_err(|e| e.to_string())?;
        }
    }

    // ---------------------------------------------------------
    // SHEET 6: 6_Buku_Kas_Pembayaran
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("6_Buku_Kas_Pembayaran").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "BUKU KAS PEMBAYARAN & JEJAK AUDIT",
            &format!("Lingkup: {scope_label}"),
            8,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["No. Bayar", "Tanggal", "Ref Transaksi", "Nominal", "Metode", "No. Referensi", "Dibayar Oleh", "Status", "Alasan Batal"],
            &styles,
        )?;
        let mut stmt = conn
            .prepare(
                "SELECT p.paymentNumber, p.paymentDate, COALESCE(po.transactionId, de.expenseNumber, '-'),
                        p.amount, p.paymentMethod, p.referenceNumber, p.paidBy, p.status, p.cancellationReason
                 FROM Payment p
                 LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
                 LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
                 ORDER BY p.createdAt DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows_data: Vec<_> = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    get_opt_datetime(r, 1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();

        for (idx, item) in rows_data.iter().enumerate() {
            let r = 4 + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };

            ws.write_string_with_format(r, 0, &item.0, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, short_date(item.1.clone()), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 2, &item.2, rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 3, item.3 as f64, cf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 4, item.4.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 5, item.5.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 6, item.6.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 7, &item.7, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 8, item.8.as_deref().unwrap_or("-"), rf).map_err(|e| e.to_string())?;
        }
        for col in 0..=8 {
            ws.set_column_width(col, 19.0).map_err(|e| e.to_string())?;
        }
    }

    // ---------------------------------------------------------
    // SHEET 7: 7_Arus_Kas_Pemasukan
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("7_Arus_Kas_Pemasukan").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "LAPORAN ARUS KAS & KAS MASUK (INCOME)",
            &format!("Lingkup: {scope_label}"),
            6,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["ID Pemasukan", "Tanggal", "Kontributor / Sumber", "Jenis", "Metode", "Penerima", "Nominal"],
            &styles,
        )?;
        let sql = if pid.is_some() {
            "SELECT incomeId, date, contributor, sourceType, paymentMethod, recipient, amount
             FROM Income WHERE isDeleted = 0 AND projectId = ?1 ORDER BY date DESC"
        } else {
            "SELECT incomeId, date, contributor, sourceType, paymentMethod, recipient, amount
             FROM Income WHERE isDeleted = 0 ORDER BY date DESC"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows_data = Vec::new();
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, String>(0)?,
                get_req_datetime(r, 1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, i64>(6)?,
            ))
        };
        if let Some(p) = pid {
            for item in stmt.query_map(params![p], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        } else {
            for item in stmt.query_map([], map_row).map_err(|e| e.to_string())?.flatten() {
                rows_data.push(item);
            }
        }
        for (idx, item) in rows_data.iter().enumerate() {
            let r = 4 + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };

            ws.write_string_with_format(r, 0, &item.0, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, short_date(Some(item.1.clone())), rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 2, &item.2, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 3, &item.3, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 4, &item.4, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 5, &item.5, rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 6, item.6 as f64, cf).map_err(|e| e.to_string())?;
        }
        for col in 0..=6 {
            ws.set_column_width(col, 20.0).map_err(|e| e.to_string())?;
        }
    }

    // ---------------------------------------------------------
    // SHEET 8: 8_Analisis_Vendor
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("8_Analisis_Vendor").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "ANALISIS VENDOR & MARKETPLACE",
            &format!("Lingkup: {scope_label}"),
            3,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["Marketplace / Platform", "Toko / Vendor", "Jumlah PO", "Total Belanja"],
            &styles,
        )?;
        let mut stmt = conn
            .prepare(
                "SELECT COALESCE(marketplace, 'Lainnya'), COALESCE(sellerStoreName, 'Belum dicatat'),
                        COUNT(*), COALESCE(SUM(orderTotal), 0)
                 FROM PurchaseOrder
                 WHERE isDeleted = 0 AND purchaseStatus != 'CANCELLED'
                 GROUP BY COALESCE(marketplace, 'Lainnya'), COALESCE(sellerStoreName, 'Belum dicatat')
                 ORDER BY SUM(orderTotal) DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows_data: Vec<_> = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        for (idx, item) in rows_data.iter().enumerate() {
            let r = 4 + idx as u32;
            let zebra = idx % 2 == 1;
            let rf = if zebra { &styles.row_zebra } else { &styles.row };
            let cf = if zebra { &styles.currency_zebra } else { &styles.currency };
            let inf = if zebra { &styles.int_zebra } else { &styles.int_fmt };

            ws.write_string_with_format(r, 0, &item.0, rf).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, &item.1, rf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 2, item.2 as f64, inf).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 3, item.3 as f64, cf).map_err(|e| e.to_string())?;
        }
        for col in 0..=3 {
            ws.set_column_width(col, 24.0).map_err(|e| e.to_string())?;
        }
    }

    // ---------------------------------------------------------
    // SHEET 9: 9_Audit_Rekonsiliasi
    // ---------------------------------------------------------
    {
        let ws = wb.add_worksheet().set_name("9_Audit_Rekonsiliasi").map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "AUDIT REKONSILIASI & KEPATUHAN SISTEM",
            &format!("Lingkup: {scope_label} | Pemeriksaan Integritas Otomatis"),
            3,
            &styles,
        )?;
        write_headers(
            ws,
            3,
            &["Pemeriksaan Integritas", "Nilai A", "Nilai B", "Selisih (Harus Rp0)"],
            &styles,
        )?;

        let po_total_sum: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(orderTotal), 0) FROM PurchaseOrder WHERE isDeleted = 0",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let item_alloc_sum: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(pi.allocatedTotal), 0) FROM PurchaseItem pi
                 JOIN PurchaseOrder po ON pi.orderId = po.id WHERE po.isDeleted = 0",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);

        let checks: [(&str, i64, i64); 1] = [(
            "Rekonsiliasi Alokasi Hare-Niemeyer (Total PO vs Total Item Teralokasi)",
            po_total_sum,
            item_alloc_sum,
        )];

        for (idx, (label, a, b)) in checks.iter().enumerate() {
            let r = 4 + idx as u32;
            ws.write_string_with_format(r, 0, *label, &styles.row_bold).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 1, *a as f64, &styles.currency).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 2, *b as f64, &styles.currency).map_err(|e| e.to_string())?;
            ws.write_number_with_format(r, 3, (*a - *b) as f64, &styles.currency).map_err(|e| e.to_string())?;
        }

        let _ = BTreeMap::<String, i64>::new();
        ws.set_column_width(0, 56.0).map_err(|e| e.to_string())?;
        ws.set_column_width(1, 22.0).map_err(|e| e.to_string())?;
        ws.set_column_width(2, 22.0).map_err(|e| e.to_string())?;
        ws.set_column_width(3, 22.0).map_err(|e| e.to_string())?;
    }

    let doc_hash = sha256_hex(
        format!(
            "XLSX|{}|{}|{}|{}|{}",
            scope_label, generated_at, actor.id, actor.name, db_seal_hash
        )
        .as_bytes(),
    );
    let doc_hash_short: String = doc_hash.chars().take(16).collect();
    let db_seal_short: String = db_seal_hash.chars().take(16).collect();

    // ---------------------------------------------------------
    // SHEET 10: Metadata & Verifikasi
    // ---------------------------------------------------------
    {
        let ws = wb
            .add_worksheet()
            .set_name("10_Metadata_Verifikasi")
            .map_err(|e| e.to_string())?;
        apply_title(
            ws,
            "FRANZREPORT — METADATA & VERIFIKASI DOKUMEN RESMI",
            "Dokumen ini dilindungi watermark & proteksi lembar kerja permanen",
            2,
            &styles,
        )?;
        write_headers(ws, 3, &["Atribut Metadata", "Nilai"], &styles)?;
        let meta_rows = [
            ("Aplikasi", "FranzReport"),
            ("Lingkup Laporan", scope_label.as_str()),
            ("Diekspor Oleh", actor.name.as_str()),
            ("Peran Akun", actor.role.as_str()),
            ("Waktu Ekspor", generated_at.as_str()),
            ("ID Segel Database", db_seal_hash),
            ("Hash Dokumen (SHA-256)", doc_hash.as_str()),
            ("Status Proteksi", "TERLINDUNGI — Watermark & Struktur Terkunci"),
        ];
        for (idx, (k, v)) in meta_rows.iter().enumerate() {
            let r = 4 + idx as u32;
            ws.write_string_with_format(r, 0, *k, &styles.row_bold).map_err(|e| e.to_string())?;
            ws.write_string_with_format(r, 1, *v, &styles.row).map_err(|e| e.to_string())?;
        }
        ws.set_column_width(0, 30.0).map_err(|e| e.to_string())?;
        ws.set_column_width(1, 72.0).map_err(|e| e.to_string())?;
    }

    let props = DocProperties::new()
        .set_title(&format!("FranzReport - {scope_label}"))
        .set_subject("Laporan Keuangan Resmi FranzReport")
        .set_author(&actor.name)
        .set_company("FranzReport")
        .set_category("Laporan Keuangan")
        .set_keywords(&format!("FranzReport, Keuangan, {doc_hash_short}"))
        .set_comment(&format!(
            "Diekspor oleh {} ({}) pada {}. DB Seal: {}. Doc Hash: {}",
            actor.name, actor.role, generated_at, db_seal_short, doc_hash
        ));
    wb.set_properties(&props);

    let watermark_header = format!(
        "&C&8&K64748BFRANZREPORT OFFICIAL • DO NOT ALTER • {} • {}",
        actor.name, doc_hash_short
    );
    let watermark_footer = format!(
        "&L&8&K64748BDiekspor: {} ({})&R&8&K64748BSegel DB: {} | Hal &P/&N",
        generated_at, actor.name, db_seal_short
    );
    let sheet_pw = format!("FRZ_{doc_hash_short}");

    for ws in wb.worksheets_mut() {
        ws.set_header(&watermark_header);
        ws.set_footer(&watermark_footer);
        ws.protect_with_password(&sheet_pw);
    }

    wb.save(output_path)
        .map_err(|e| format!("Gagal menyimpan workbook Excel: {e}"))?;
    Ok(())
}
