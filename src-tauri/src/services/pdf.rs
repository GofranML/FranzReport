use chrono::Local;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::path::Path;

use crate::models::SessionUser;
use crate::services::financial::{get_category_budget_analysis, get_summary_metrics};
use crate::services::security::sha256_hex;

// Standard PDF padding string (32 bytes per PDF 1.7 spec Algorithm 2)
const PDF_PADDING: [u8; 32] = [
    0x28, 0xBF, 0x4E, 0x5E, 0x4E, 0x75, 0x8A, 0x41, 0x64, 0x00, 0x4E, 0x56, 0xFF, 0xFA, 0x01, 0x08,
    0x2E, 0x2E, 0x00, 0xB6, 0xD0, 0x68, 0x3E, 0x80, 0x2F, 0x0C, 0xA9, 0xFE, 0x64, 0x53, 0x69, 0x7A,
];

//Minimal MD5 implementation (RFC 1321) for PDF 1.4 Standard Security Handler (V=2, R=3)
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
    file_id: [u8; 16],
    o_entry: [u8; 32],
    u_entry: [u8; 32],
    p_val: i32,
    enc_key: [u8; 16],
}

impl PdfSecurity {
    fn new(owner_pw: &[u8], file_id: [u8; 16]) -> Self {
        let p_val: i32 = -1852; // Allows high-res print, forbids modify/copy/annotations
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
            file_id,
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

    // Build logical lines across pages (A4: 595 x 842 pt)
    let mut lines: Vec<(bool, String)> = Vec::new();
    lines.push((true, "FRANZREPORT - LAPORAN KEUANGAN RESMI".to_string()));
    lines.push((false, format!("Lingkup: {scope_label}")));
    lines.push((false, format!("Diekspor oleh: {} ({}) | Waktu: {}", actor.name, actor.role, generated_at)));
    lines.push((false, format!("Segel DB: {db_seal_short} | Hash Dokumen: {doc_hash_short}")));
    lines.push((false, "------------------------------------------------------------------------------------".to_string()));
    lines.push((true, "1. RINGKASAN EKSEKUTIF (KPI)".to_string()));
    lines.push((false, format!("Total Pagu Anggaran       : {}", format_idr(summary.total_budget))));
    lines.push((false, format!("Total Realisasi Belanja   : {}", format_idr(summary.total_realized_expenses))));
    lines.push((false, format!("Sisa Pagu Anggaran        : {}", format_idr(summary.remaining_budget))));
    lines.push((false, format!("Utilisasi Anggaran        : {:.2}%", summary.budget_utilization_rate)));
    lines.push((false, format!("Total Kas Masuk (Income)  : {}", format_idr(summary.total_income))));
    lines.push((false, format!("Total Arus Kas Keluar     : {}", format_idr(summary.total_cash_outflow))));
    lines.push((false, format!("Sisa Kewajiban Bayar      : {}", format_idr(summary.outstanding_liabilities))));
    lines.push((false, format!("Saldo Kas Riil Tersedia   : {}", format_idr(summary.available_cash_balance))));
    lines.push((false, String::new()));

    lines.push((true, "2. ANALISIS ANGGARAN PER KATEGORI".to_string()));
    if categories.is_empty() {
        lines.push((false, "Belum ada kategori anggaran.".to_string()));
    } else {
        lines.push((true, format!("{:<22} {:>16} {:>16} {:>16} {:>8}", "Kategori", "Pagu", "Realisasi", "Sisa", "Status")));
        for c in &categories {
            lines.push((
                false,
                format!(
                    "{:<22} {:>16} {:>16} {:>16} {:>8}",
                    trunc(&c.category, 22),
                    format_idr(c.allocated_amount),
                    format_idr(c.realized_amount),
                    format_idr(c.remaining_amount),
                    trunc(&c.status, 8)
                ),
            ));
        }
    }
    lines.push((false, String::new()));

    // Purchase Orders
    lines.push((true, "3. DAFTAR PURCHASE ORDER (PO)".to_string()));
    {
        let sql = if pid.is_some() {
            "SELECT transactionId, COALESCE(orderDate,''), COALESCE(marketplace,'Umum'), orderTotal, paymentStatus
             FROM PurchaseOrder WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC LIMIT 100"
        } else {
            "SELECT transactionId, COALESCE(orderDate,''), COALESCE(marketplace,'Umum'), orderTotal, paymentStatus
             FROM PurchaseOrder WHERE isDeleted = 0 ORDER BY createdAt DESC LIMIT 100"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(p) = pid {
            stmt.query(params![p])
        } else {
            stmt.query([])
        }
        .map_err(|e| e.to_string())?;
        let mut count = 0;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            if count == 0 {
                lines.push((true, format!("{:<18} {:<12} {:<16} {:>16} {:>10}", "ID Transaksi", "Tanggal", "Marketplace", "Total", "Status")));
            }
            let tid: String = r.get(0).unwrap_or_default();
            let dt: String = r.get(1).unwrap_or_default();
            let mkt: String = r.get(2).unwrap_or_default();
            let tot: i64 = r.get(3).unwrap_or(0);
            let st: String = r.get(4).unwrap_or_default();
            lines.push((
                false,
                format!(
                    "{:<18} {:<12} {:<16} {:>16} {:>10}",
                    trunc(&tid, 18),
                    trunc(&dt, 10),
                    trunc(&mkt, 16),
                    format_idr(tot),
                    trunc(&st, 10)
                ),
            ));
            count += 1;
        }
        if count == 0 {
            lines.push((false, "Belum ada Purchase Order.".to_string()));
        }
    }
    lines.push((false, String::new()));

    // Direct Expenses
    lines.push((true, "4. PENGELUARAN LANGSUNG (NON-PO)".to_string()));
    {
        let sql = if pid.is_some() {
            "SELECT expenseNumber, expenseDate, title, amount, paymentStatus
             FROM DirectExpense WHERE isDeleted = 0 AND projectId = ?1 ORDER BY createdAt DESC LIMIT 100"
        } else {
            "SELECT expenseNumber, expenseDate, title, amount, paymentStatus
             FROM DirectExpense WHERE isDeleted = 0 ORDER BY createdAt DESC LIMIT 100"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(p) = pid {
            stmt.query(params![p])
        } else {
            stmt.query([])
        }
        .map_err(|e| e.to_string())?;
        let mut count = 0;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            if count == 0 {
                lines.push((true, format!("{:<16} {:<12} {:<22} {:>16} {:>10}", "No. Biaya", "Tanggal", "Judul", "Jumlah", "Status")));
            }
            let num: String = r.get(0).unwrap_or_default();
            let dt: String = r.get(1).unwrap_or_default();
            let title: String = r.get(2).unwrap_or_default();
            let amt: i64 = r.get(3).unwrap_or(0);
            let st: String = r.get(4).unwrap_or_default();
            lines.push((
                false,
                format!(
                    "{:<16} {:<12} {:<22} {:>16} {:>10}",
                    trunc(&num, 16),
                    trunc(&dt, 10),
                    trunc(&title, 22),
                    format_idr(amt),
                    trunc(&st, 10)
                ),
            ));
            count += 1;
        }
        if count == 0 {
            lines.push((false, "Belum ada Pengeluaran Langsung.".to_string()));
        }
    }

    // Paginate lines (46 lines per page)
    let lines_per_page = 46usize;
    let total_pages = lines.len().div_ceil(lines_per_page).max(1);
    let mut page_streams: Vec<Vec<u8>> = Vec::with_capacity(total_pages);

    let wm_text = format!(
        "FRANZREPORT OFFICIAL  |  {}  |  {}",
        actor.name.to_uppercase(),
        &generated_at[..10]
    );

    for page_idx in 0..total_pages {
        let start = page_idx * lines_per_page;
        let end = ((page_idx + 1) * lines_per_page).min(lines.len());
        let mut s = String::new();

        // 1. Diagonal tiled watermark across page (light slate gray, 45 deg)
        s.push_str("q\n0.88 0.90 0.93 rg\n/F2 22 Tf\n");
        for wy in [180, 420, 660] {
            s.push_str(&format!(
                "BT 0.7071 0.7071 -0.7071 0.7071 95 {wy} Tm ({}) Tj ET\n",
                pdf_escape(&wm_text)
            ));
        }
        s.push_str("Q\n");

        // 2. Main report text
        let mut y = 785i32;
        for (is_bold, text) in &lines[start..end] {
            let font = if *is_bold { "/F2" } else { "/F1" };
            let size = if *is_bold { 9 } else { 8 };
            s.push_str(&format!(
                "BT {font} {size} Tf 0.06 0.09 0.16 rg 40 {y} Td ({}) Tj ET\n",
                pdf_escape(text)
            ));
            y -= 15;
        }

        // 3. Footer verification stamp
        let footer = format!(
            "FRANZREPORT OFFICIAL | Diekspor: {} ({}) | Segel DB: {} | Doc: {} | Hal {}/{}",
            actor.name,
            generated_at,
            db_seal_short,
            doc_hash_short,
            page_idx + 1,
            total_pages
        );
        s.push_str(&format!(
            "BT /F1 7 Tf 0.39 0.45 0.55 rg 40 28 Td ({}) Tj ET\n",
            pdf_escape(&footer)
        ));

        page_streams.push(s.into_bytes());
    }

    // Build PDF objects & encrypt with RC4-128
    let mut file_id_hash = Sha256::new();
    file_id_hash.update(doc_hash.as_bytes());
    let file_id_digest = file_id_hash.finalize();
    let mut file_id = [0u8; 16];
    file_id.copy_from_slice(&file_id_digest[..16]);

    let owner_pw = format!("FRZ_OWN_{doc_hash_short}");
    let sec = PdfSecurity::new(owner_pw.as_bytes(), file_id);

    // Object numbering:
    // 1: Catalog
    // 2: Pages
    // 3: Font F1 (Courier)
    // 4: Font F2 (Courier-Bold)
    // 5: Info
    // 6: Encrypt
    // 7..(7+2*total_pages): Page + Content pairs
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
