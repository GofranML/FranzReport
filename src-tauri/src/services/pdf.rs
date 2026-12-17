use chrono::Local;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::path::Path;

use crate::models::SessionUser;
use crate::services::financial::{get_category_budget_analysis, get_summary_metrics};
use crate::services::security::sha256_hex;

const PDF_PADDING: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

fn md5(data: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
        0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
        0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
        0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
        0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];

    let mut msg = data.to_vec();
    let orig_len_bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&orig_len_bits.to_le_bytes());

    let (mut a0, mut b0, mut c0, mut d0) = (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | ((!b) & d), i),
                16..=31 => ((d & b) | ((!d) & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | (!d)), (7 * i) % 16),
            };
            let temp = d;
            d = c;
            c = b;
            b = b.wrapping_add(a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]).rotate_left(S[i]));
            a = temp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&a0.to_le_bytes());
    out[4..8].copy_from_slice(&b0.to_le_bytes());
    out[8..12].copy_from_slice(&c0.to_le_bytes());
    out[12..16].copy_from_slice(&d0.to_le_bytes());
    out
}

fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut s = [0u8; 256];
    for i in 0..256 {
        s[i] = i as u8;
    }
    let mut j: usize = 0;
    for i in 0..256 {
        j = (j + s[i] as usize + key[i % key.len()] as usize) % 256;
        s.swap(i, j);
    }
    let mut i: usize = 0;
    j = 0;
    let mut out = Vec::with_capacity(data.len());
    for &b in data {
        i = (i + 1) % 256;
        j = (j + s[i] as usize) % 256;
        s.swap(i, j);
        let k = s[(s[i] as usize + s[j] as usize) % 256];
        out.push(b ^ k);
    }
    out
}

fn pad_password(pw: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let n = pw.len().min(32);
    out[..n].copy_from_slice(&pw[..n]);
    if n < 32 {
        out[n..].copy_from_slice(&PDF_PADDING[..(32 - n)]);
    }
    out
}

struct PdfSecurity {
    o_entry: [u8; 32],
    u_entry: [u8; 32],
    p_val: i32,
    enc_key: [u8; 16],
}

impl PdfSecurity {
    fn new(owner_pw: &[u8], file_id: [u8; 16]) -> Self {
        let p_val: i32 = -1852;
        let owner_padded = pad_password(owner_pw);
        let mut digest = md5(&owner_padded);
        for _ in 0..50 {
            digest = md5(&digest);
        }
        let user_padded = pad_password(b"");
        let mut o_entry_vec = rc4(&digest, &user_padded);
        for i in 1u8..=19 {
            let mut k = digest;
            for b in k.iter_mut() {
                *b ^= i;
            }
            o_entry_vec = rc4(&k, &o_entry_vec);
        }
        let mut o_entry = [0u8; 32];
        o_entry.copy_from_slice(&o_entry_vec[..32]);

        let mut key_input = Vec::with_capacity(32 + 32 + 4 + 16);
        key_input.extend_from_slice(&user_padded);
        key_input.extend_from_slice(&o_entry);
        key_input.extend_from_slice(&p_val.to_le_bytes());
        key_input.extend_from_slice(&file_id);
        let mut enc_key = md5(&key_input);
        for _ in 0..50 {
            enc_key = md5(&enc_key);
        }

        let mut u_input = Vec::with_capacity(32 + 16);
        u_input.extend_from_slice(&PDF_PADDING);
        u_input.extend_from_slice(&file_id);
        let u_hash = md5(&u_input);
        let mut u_vec = rc4(&enc_key, &u_hash);
        for i in 1u8..=19 {
            let mut k = enc_key;
            for b in k.iter_mut() {
                *b ^= i;
            }
            u_vec = rc4(&k, &u_vec);
        }
        let mut u_entry = [0u8; 32];
        u_entry[..16].copy_from_slice(&u_vec[..16]);
        u_entry[16..].copy_from_slice(&PDF_PADDING[..16]);

        Self {
            o_entry,
            u_entry,
            p_val,
            enc_key,
        }
    }

    fn encrypt_bytes(&self, obj_num: u32, gen_num: u16, data: &[u8]) -> Vec<u8> {
        let mut input = Vec::with_capacity(16 + 5);
        input.extend_from_slice(&self.enc_key);
        input.extend_from_slice(&obj_num.to_le_bytes()[..3]);
        input.extend_from_slice(&gen_num.to_le_bytes());
        let obj_key = md5(&input);
        rc4(&obj_key, data)
    }
}

fn pdf_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let c = if ch.is_ascii() { ch } else { '?' };
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\r' | '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

fn format_idr(val: i64) -> String {
    let neg = val < 0;
    let s = val.abs().to_string();
    let mut out = String::new();
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    let rev: String = out.chars().rev().collect();
    if neg {
        format!("-Rp {rev}")
    } else {
        format!("Rp {rev}")
    }
}

fn trunc(s: &str, max: usize) -> String {
    let mut out: String = s.chars().take(max).collect();
    if s.chars().count() > max && max > 3 {
        out = s.chars().take(max - 3).collect();
        out.push_str("...");
    }
    out
}

struct PdfCanvas {
    pages: Vec<String>,
    current: String,
    y: i32,
    wm_text: String,
}

impl PdfCanvas {
    fn new(wm_text: String) -> Self {
        let mut c = Self {
            pages: Vec::new(),
            current: String::new(),
            y: 800,
            wm_text,
        };
        c.begin_page_watermark();
        c
    }

    fn begin_page_watermark(&mut self) {
        self.current.push_str("q\n0.90 0.92 0.95 rg\n/F2 20 Tf\n");
        for wy in [180, 420, 660] {
            self.current.push_str(&format!(
                "BT 0.7071 0.7071 -0.7071 0.7071 95 {wy} Tm ({}) Tj ET\n",
                pdf_escape(&self.wm_text)
            ));
        }
        self.current.push_str("Q\n");
    }

    fn ensure_space(&mut self, needed: i32) {
        if self.y - needed < 56 {
            let finished = std::mem::take(&mut self.current);
            self.pages.push(finished);
            self.y = 795;
            self.begin_page_watermark();
        }
    }

    fn draw_banner(&mut self, title: &str, meta1: &str, meta2: &str) {
        self.current.push_str("0.06 0.09 0.16 rg 36 744 523 64 re f\n");
        self.current.push_str(&format!(
            "BT /F2 13 Tf 1 1 1 rg 48 786 Td ({}) Tj ET\n",
            pdf_escape(title)
        ));
        self.current.push_str(&format!(
            "BT /F1 8 Tf 0.80 0.85 0.92 rg 48 768 Td ({}) Tj ET\n",
            pdf_escape(meta1)
        ));
        self.current.push_str(&format!(
            "BT /F1 7.5 Tf 0.65 0.72 0.82 rg 48 754 Td ({}) Tj ET\n",
            pdf_escape(meta2)
        ));
        self.y = 726;
    }

    fn draw_section(&mut self, title: &str) {
        self.ensure_space(34);
        self.y -= 6;
        let rect_y = self.y - 4;
        self.current
            .push_str(&format!("0.93 0.96 1.00 rg 36 {rect_y} 523 18 re f\n"));
        self.current
            .push_str(&format!("0.15 0.39 0.92 rg 36 {rect_y} 4 18 re f\n"));
        self.current.push_str(&format!(
            "BT /F2 9.5 Tf 0.06 0.09 0.16 rg 46 {} Td ({}) Tj ET\n",
            self.y + 1,
            pdf_escape(title)
        ));
        self.y -= 20;
    }

    fn draw_table_header(&mut self, text: &str) {
        self.ensure_space(20);
        let rect_y = self.y - 4;
        self.current
            .push_str(&format!("0.11 0.16 0.27 rg 36 {rect_y} 523 16 re f\n"));
        self.current.push_str(&format!(
            "BT /F2 7.5 Tf 1 1 1 rg 42 {} Td ({}) Tj ET\n",
            self.y,
            pdf_escape(text)
        ));
        self.y -= 17;
    }

    fn draw_row(&mut self, text: &str, zebra: bool, bold: bool) {
        self.ensure_space(16);
        if zebra {
            let rect_y = self.y - 3;
            self.current
                .push_str(&format!("0.97 0.98 0.99 rg 36 {rect_y} 523 14 re f\n"));
        }
        let font = if bold { "/F2" } else { "/F1" };
        self.current.push_str(&format!(
            "BT {font} 7.5 Tf 0.12 0.16 0.23 rg 42 {} Td ({}) Tj ET\n",
            self.y,
            pdf_escape(text)
        ));
        self.y -= 14;
    }

    fn draw_sub_row(&mut self, text: &str) {
        self.ensure_space(13);
        self.current.push_str(&format!(
            "BT /F1 7 Tf 0.39 0.45 0.55 rg 52 {} Td ({}) Tj ET\n",
            self.y,
            pdf_escape(text)
        ));
        self.y -= 12;
    }

    fn finish(mut self, actor_name: &str, generated_at: &str, db_seal_short: &str, doc_hash_short: &str) -> Vec<Vec<u8>> {
        if !self.current.is_empty() {
            self.pages.push(self.current);
        }
        let total_pages = self.pages.len().max(1);
        self.pages
            .into_iter()
            .enumerate()
            .map(|(idx, mut body)| {
                let footer = format!(
                    "FRANZREPORT OFFICIAL | Diekspor: {} ({}) | Segel DB: {} | Doc: {} | Hal {}/{}",
                    actor_name,
                    generated_at,
                    db_seal_short,
                    doc_hash_short,
                    idx + 1,
                    total_pages
                );
                body.push_str(&format!(
                    "0.88 0.90 0.94 RG 0.5 w 36 40 m 559 40 l S\nBT /F1 7 Tf 0.39 0.45 0.55 rg 36 28 Td ({}) Tj ET\n",
                    pdf_escape(&footer)
                ));
                body.into_bytes()
            })
            .collect()
    }
}

pub fn generate_pdf_report(
    conn: &Connection,
    project_id: Option<&str>,
    output_path: &Path,
    actor: &SessionUser,
    db_seal_hash: &str,
) -> Result<(), String> {
    let pid = project_id.filter(|s| !s.is_empty() && *s != "ALL");
    let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let pdf_date = Local::now().format("D:%Y%m%d%H%M%S+07'00'").to_string();

    let scope_label = match pid {
        Some(p) => conn
            .query_row("SELECT code || ' - ' || name FROM Project WHERE id = ?1", params![p], |r| {
                r.get::<_, String>(0)
            })
            .unwrap_or_else(|_| p.to_string()),
        None => "Semua Proyek (Portofolio Gabungan)".to_string(),
    };

    let summary = get_summary_metrics(conn, pid)?;
    let categories = get_category_budget_analysis(conn, pid)?;

    let doc_hash = sha256_hex(
        format!(
            "PDF|{}|{}|{}|{}|{}",
            scope_label, generated_at, actor.id, actor.name, db_seal_hash
        )
        .as_bytes(),
    );
    let doc_hash_short: String = doc_hash.chars().take(16).collect();
    let db_seal_short: String = db_seal_hash.chars().take(16).collect();

    let wm_text = format!(
        "FRANZREPORT OFFICIAL  |  {}  |  {}",
        actor.name.to_uppercase(),
        &generated_at[..10]
    );
    let mut canvas = PdfCanvas::new(wm_text);

    canvas.draw_banner(
        "FRANZREPORT - LAPORAN KEUANGAN RESMI",
        &format!("Lingkup: {}", trunc(&scope_label, 88)),
        &format!(
            "Diekspor: {} ({}) | Waktu: {} | Segel: {} | Doc: {}",
            actor.name, actor.role, generated_at, db_seal_short, doc_hash_short
        ),
    );

    // 1. Ringkasan Eksekutif
    canvas.draw_section("1. RINGKASAN EKSEKUTIF (KPI)");
    let kpis = [
        ("Total Pagu Anggaran", format_idr(summary.total_budget)),
        ("Total Realisasi Belanja", format_idr(summary.total_realized_expenses)),
        ("Sisa Pagu Anggaran", format_idr(summary.remaining_budget)),
        ("Utilisasi Anggaran", format!("{:.2}%", summary.budget_utilization_rate)),
        ("Total Kas Masuk (Income)", format_idr(summary.total_income)),
        ("Total Arus Kas Keluar (Paid)", format_idr(summary.total_cash_outflow)),
        ("Sisa Kewajiban Bayar", format_idr(summary.outstanding_liabilities)),
        ("Saldo Kas Riil Tersedia", format_idr(summary.available_cash_balance)),
    ];
    for (idx, (label, val)) in kpis.iter().enumerate() {
        canvas.draw_row(&format!("{:<34} : {}", label, val), idx % 2 == 1, idx == 7);
    }

    // 2. Analisis Anggaran
    canvas.draw_section("2. ANALISIS ANGGARAN PER KATEGORI");
    if categories.is_empty() {
        canvas.draw_row("Belum ada kategori anggaran.", false, false);
    } else {
        canvas.draw_table_header(&format!(
            "{:<24} {:>16} {:>16} {:>16} {:>8} {:>10}",
            "Kategori", "Pagu", "Realisasi", "Sisa", "Pakai%", "Status"
        ));
        for (idx, c) in categories.iter().enumerate() {
            canvas.draw_row(
                &format!(
                    "{:<24} {:>16} {:>16} {:>16} {:>7.1}% {:>10}",
                    trunc(&c.category, 24),
                    format_idr(c.allocated_amount),
                    format_idr(c.realized_amount),
                    format_idr(c.remaining_amount),
                    c.utilization_rate,
                    trunc(&c.status, 10)
                ),
                idx % 2 == 1,
                false,
            );
        }
    }

    // 3. Purchase Orders (with Nama Pembeli & Item breakdown)
    canvas.draw_section("3. DAFTAR PURCHASE ORDER (PO) & NAMA PEMBELI");
    {
        let sql = if pid.is_some() {
            "SELECT id, transactionId, COALESCE(orderDate,''), COALESCE(purchaserName,'-'), COALESCE(marketplace,'Umum'), orderTotal, paidAmount, paymentStatus
             FROM PurchaseOrder WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC LIMIT 120"
        } else {
            "SELECT id, transactionId, COALESCE(orderDate,''), COALESCE(purchaserName,'-'), COALESCE(marketplace,'Umum'), orderTotal, paidAmount, paymentStatus
             FROM PurchaseOrder WHERE isDeleted = 0 ORDER BY createdAt DESC LIMIT 120"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(p) = pid {
            stmt.query(params![p])
        } else {
            stmt.query([])
        }
        .map_err(|e| e.to_string())?;
        let mut idx = 0usize;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            if idx == 0 {
                canvas.draw_table_header(&format!(
                    "{:<16} {:<10} {:<16} {:<13} {:>14} {:>14} {:>7}",
                    "ID Transaksi", "Tanggal", "Nama Pembeli", "Marketplace", "Total", "Dibayar", "Status"
                ));
            }
            let po_id: String = r.get(0).unwrap_or_default();
            let tid: String = r.get(1).unwrap_or_default();
            let dt: String = r.get(2).unwrap_or_default();
            let buyer: String = r.get(3).unwrap_or_else(|_| "-".to_string());
            let mkt: String = r.get(4).unwrap_or_default();
            let tot: i64 = r.get(5).unwrap_or(0);
            let paid: i64 = r.get(6).unwrap_or(0);
            let st: String = r.get(7).unwrap_or_default();

            canvas.draw_row(
                &format!(
                    "{:<16} {:<10} {:<16} {:<13} {:>14} {:>14} {:>7}",
                    trunc(&tid, 16),
                    trunc(&dt, 10),
                    trunc(&buyer, 16),
                    trunc(&mkt, 13),
                    format_idr(tot),
                    format_idr(paid),
                    trunc(&st, 7)
                ),
                idx % 2 == 1,
                true,
            );

            // Item breakdown for readability
            if let Ok(mut item_stmt) = conn.prepare(
                "SELECT productName, category, quantity, allocatedTotal FROM PurchaseItem WHERE orderId = ?1",
            ) {
                if let Ok(mut item_rows) = item_stmt.query(params![po_id]) {
                    while let Ok(Some(ir)) = item_rows.next() {
                        let pname: String = ir.get(0).unwrap_or_default();
                        let cat: String = ir.get(1).unwrap_or_default();
                        let qty: i64 = ir.get(2).unwrap_or(1);
                        let alloc: i64 = ir.get(3).unwrap_or(0);
                        canvas.draw_sub_row(&format!(
                            "  - {} [{}] ({}x) = {}",
                            trunc(&pname, 44),
                            trunc(&cat, 16),
                            qty,
                            format_idr(alloc)
                        ));
                    }
                }
            }
            idx += 1;
        }
        if idx == 0 {
            canvas.draw_row("Belum ada Purchase Order.", false, false);
        }
    }

    // 4. Direct Expenses (with Nama Pembeli)
    canvas.draw_section("4. PENGELUARAN LANGSUNG (NON-PO)");
    {
        let sql = if pid.is_some() {
            "SELECT expenseNumber, expenseDate, COALESCE(purchaserName,'-'), title, amount, paymentStatus
             FROM DirectExpense WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC LIMIT 120"
        } else {
            "SELECT expenseNumber, expenseDate, COALESCE(purchaserName,'-'), title, amount, paymentStatus
             FROM DirectExpense WHERE isDeleted = 0 ORDER BY createdAt DESC LIMIT 120"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(p) = pid {
            stmt.query(params![p])
        } else {
            stmt.query([])
        }
        .map_err(|e| e.to_string())?;
        let mut idx = 0usize;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            if idx == 0 {
                canvas.draw_table_header(&format!(
                    "{:<15} {:<10} {:<16} {:<24} {:>15} {:>8}",
                    "No. Biaya", "Tanggal", "Nama Pembeli", "Keterangan", "Jumlah", "Status"
                ));
            }
            let num: String = r.get(0).unwrap_or_default();
            let dt: String = r.get(1).unwrap_or_default();
            let buyer: String = r.get(2).unwrap_or_else(|_| "-".to_string());
            let title: String = r.get(3).unwrap_or_default();
            let amt: i64 = r.get(4).unwrap_or(0);
            let st: String = r.get(5).unwrap_or_default();
            canvas.draw_row(
                &format!(
                    "{:<15} {:<10} {:<16} {:<24} {:>15} {:>8}",
                    trunc(&num, 15),
                    trunc(&dt, 10),
                    trunc(&buyer, 16),
                    trunc(&title, 24),
                    format_idr(amt),
                    trunc(&st, 8)
                ),
                idx % 2 == 1,
                false,
            );
            idx += 1;
        }
        if idx == 0 {
            canvas.draw_row("Belum ada Pengeluaran Langsung.", false, false);
        }
    }

    // 5. Payments
    canvas.draw_section("5. RIWAYAT PEMBAYARAN");
    {
        let sql = if pid.is_some() {
            "SELECT p.paymentNumber, COALESCE(p.paymentDate,''), COALESCE(p.paidBy,'-'), COALESCE(p.paymentMethod,'-'), p.amount, p.status
             FROM Payment p
             LEFT JOIN PurchaseOrder po ON p.purchaseOrderId = po.id
             LEFT JOIN DirectExpense de ON p.directExpenseId = de.id
             WHERE COALESCE(po.projectId, de.projectId) = ?1
             ORDER BY p.createdAt DESC LIMIT 120"
        } else {
            "SELECT paymentNumber, COALESCE(paymentDate,''), COALESCE(paidBy,'-'), COALESCE(paymentMethod,'-'), amount, status
             FROM Payment ORDER BY createdAt DESC LIMIT 120"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(p) = pid {
            stmt.query(params![p])
        } else {
            stmt.query([])
        }
        .map_err(|e| e.to_string())?;
        let mut idx = 0usize;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            if idx == 0 {
                canvas.draw_table_header(&format!(
                    "{:<16} {:<10} {:<18} {:<15} {:>15} {:>9}",
                    "No. Bayar", "Tanggal", "Dibayar Oleh", "Metode", "Jumlah", "Status"
                ));
            }
            let num: String = r.get(0).unwrap_or_default();
            let dt: String = r.get(1).unwrap_or_default();
            let paid_by: String = r.get(2).unwrap_or_else(|_| "-".to_string());
            let method: String = r.get(3).unwrap_or_else(|_| "-".to_string());
            let amt: i64 = r.get(4).unwrap_or(0);
            let st: String = r.get(5).unwrap_or_default();
            canvas.draw_row(
                &format!(
                    "{:<16} {:<10} {:<18} {:<15} {:>15} {:>9}",
                    trunc(&num, 16),
                    trunc(&dt, 10),
                    trunc(&paid_by, 18),
                    trunc(&method, 15),
                    format_idr(amt),
                    trunc(&st, 9)
                ),
                idx % 2 == 1,
                false,
            );
            idx += 1;
        }
        if idx == 0 {
            canvas.draw_row("Belum ada pembayaran tercatat.", false, false);
        }
    }

    let page_streams = canvas.finish(&actor.name, &generated_at, &db_seal_short, &doc_hash_short);
    let total_pages = page_streams.len();

    let mut file_id_hash = Sha256::new();
    file_id_hash.update(doc_hash.as_bytes());
    let file_id_digest = file_id_hash.finalize();
    let mut file_id = [0u8; 16];
    file_id.copy_from_slice(&file_id_digest[..16]);

    let owner_pw = format!("FRZ_OWN_{doc_hash_short}");
    let sec = PdfSecurity::new(owner_pw.as_bytes(), file_id);

    let mut objects: Vec<(u32, Vec<u8>)> = Vec::new();
    let mut page_refs = String::new();
    for i in 0..total_pages {
        let page_obj = 7 + (i as u32) * 2;
        page_refs.push_str(&format!("{page_obj} 0 R "));
    }

    objects.push((1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()));
    objects.push((
        2,
        format!("<< /Type /Pages /Kids [ {page_refs}] /Count {total_pages} >>").into_bytes(),
    ));
    objects.push((3, b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_vec()));
    objects.push((4, b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold >>".to_vec()));

    let enc_str = |obj_num: u32, val: &str| -> String {
        let cipher = sec.encrypt_bytes(obj_num, 0, val.as_bytes());
        format!("<{}>", hex::encode_upper(cipher))
    };

    let info_dict = format!(
        "<< /Title {} /Author {} /Subject {} /Keywords {} /Creator {} /Producer {} /CreationDate {} /ModDate {} >>",
        enc_str(5, &format!("FranzReport - {scope_label}")),
        enc_str(5, &actor.name),
        enc_str(5, "Laporan Keuangan Resmi FranzReport"),
        enc_str(5, &format!("FranzReport, {doc_hash_short}")),
        enc_str(5, "FranzReport Native Rust Engine"),
        enc_str(5, "FranzReport PDF Security Engine"),
        enc_str(5, &pdf_date),
        enc_str(5, &pdf_date),
    );
    objects.push((5, info_dict.into_bytes()));

    let encrypt_dict = format!(
        "<< /Filter /Standard /V 2 /R 3 /Length 128 /P {} /O <{}> /U <{}> >>",
        sec.p_val,
        hex::encode_upper(sec.o_entry),
        hex::encode_upper(sec.u_entry)
    );
    objects.push((6, encrypt_dict.into_bytes()));

    for (i, stream_bytes) in page_streams.iter().enumerate() {
        let page_obj = 7 + (i as u32) * 2;
        let content_obj = page_obj + 1;
        let page_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_obj} 0 R >>"
        );
        objects.push((page_obj, page_dict.into_bytes()));

        let encrypted_stream = sec.encrypt_bytes(content_obj, 0, stream_bytes);
        let mut content_body = Vec::new();
        content_body.extend_from_slice(
            format!("<< /Length {} >>\nstream\n", encrypted_stream.len()).as_bytes(),
        );
        content_body.extend_from_slice(&encrypted_stream);
        content_body.extend_from_slice(b"\nendstream");
        objects.push((content_obj, content_body));
    }

    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = vec![0usize; objects.len() + 1];

    for (obj_num, body) in &objects {
        offsets[*obj_num as usize] = pdf.len();
        pdf.extend_from_slice(format!("{obj_num} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }

    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for off in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }

    let file_id_hex = hex::encode_upper(file_id);
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R /Encrypt 6 0 R /ID [<{file_id_hex}><{file_id_hex}>] >>\nstartxref\n{xref_offset}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );

    std::fs::write(output_path, &pdf).map_err(|e| format!("Gagal menyimpan file PDF: {e}"))?;
    Ok(())
}
