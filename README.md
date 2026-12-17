# FranzReport

Aplikasi desktop manajemen keuangan multi-proyek berbasis **Rust + Tauri v2 + SQLite + React**, dirancang ringan tanpa animasi, aman dengan autentikasi PIN, dan dilengkapi database anti-modifikasi.

---

## Download Aplikasi (Windows x64)

Unduh installer resmi versi terbaru langsung dari GitHub Releases:

- **Halaman Releases Terbaru**: [Download FranzReport Releases](https://github.com/GofranML/FranzReport/releases/latest)
- **Direct Installer (Windows 64-bit)**: [`FranzReport_2.0.0_x64-setup.exe`](https://github.com/GofranML/FranzReport/releases/download/v2.0.0/FranzReport_2.0.0_x64-setup.exe)

---

## Fitur Utama

### Manajemen Keuangan & Proyek
- **Multi-Proyek & Anggaran**: Kelola target pagu anggaran per proyek dan per kategori dengan pemantauan variansi real-time.
- **Purchase Orders (PO) & Alokasi Hare-Niemeyer**: Perhitungan alokasi ongkir, diskon, dan biaya layanan ke setiap item secara presisi hingga ke rupiah terkecil.
- **Pengeluaran Langsung (Non-PO)**: Pencatatan biaya operasional, transport, jasa, dan konsumsi.
- **Buku Kas & Pembayaran**: Pelacakan status pembayaran (`UNPAID`, `PARTIAL`, `PAID`) dengan jejak audit pembatalan.
- **Kas Masuk (Income & Hibah)** & **Brankas Dokumen**: Pencatatan dana masuk dan penyimpanan bukti transaksi (struk, kuitansi, faktur).

### Keamanan & Integritas Data
- **Login Berbasis PIN (PBKDF2-HMAC-SHA256)**: Masuk cepat menggunakan PIN 4–8 digit dengan proteksi *rate-limiting* (lockout otomatis setelah 5x salah).
- **Peran Akun (Developer & Finance)**:
  - Akun **Developer** (maksimal 1 akun, yaitu akun pertama yang terdaftar) memiliki akses penuh termasuk **Manajemen Akun** dan **Migrasi Database Lama**.
  - Akun **Finance** dapat mengelola transaksi dan laporan, serta mengubah PIN sendiri di halaman **Profil Akun** (nama akun terkunci permanen).
- **Log Aktivitas Permanen**: Setiap aktivitas (login, tambah/ubah/hapus data, ekspor, hingga percobaan manipulasi database) tercatat beserta aktornya dan dilindungi trigger SQLite agar tidak dapat dihapus atau diubah.
- **Database Anti-Modifikasi (HMAC-SHA256)**: Setiap penyimpanan data menyegel isi database secara kriptografis. Database palsu atau hasil modifikasi eksternal akan ditolak otomatis saat diunggah dan dicatat sebagai pelanggaran keamanan.

### Ekspor Laporan Resmi
- **Ekspor PDF (`.pdf`)**: Dilengkapi metadata lengkap, footer verifikasi hash, watermark diagonal permanen di setiap halaman, dan enkripsi RC4-128.
- **Ekspor Excel (`.xlsx`)**: Buku kerja lengkap dengan sheet `10_Metadata_Verifikasi`, watermark header/footer, dan proteksi kata sandi pada setiap lembar kerja.

### Performa Ringan
- **Zero-Animation UI**: Seluruh animasi dan transisi dinonaktifkan secara global agar aplikasi sangat responsif di berbagai spesifikasi perangkat.

---

## Panduan Instalasi & Migrasi Data Lama

1. Jalankan `FranzReport_2.0.0_x64-setup.exe` untuk menginstal aplikasi.
2. Pada saat pertama kali dibuka, daftarkan **Akun Developer Pertama** (Nama Lengkap + PIN 4–8 digit).
3. *(Opsional — Migrasi dari aplikasi web lama)*:
   - Buka menu **Laporan & Database** → **Migrasi Aplikasi Lama (Khusus Developer)**.
   - Klik **Impor financial.db Lama** dan pilih file `financial.db` dari aplikasi lama.
   - Seluruh 9 tabel beserta metadata asli (`id`, `createdAt`, `updatedAt`, `timestamp`, `orderDate`, dll.) serta folder `uploads/` akan dimigrasikan secara otomatis.

---

## Pengembangan (Development)

### Prasyarat
- **Node.js** 18+ & **npm**
- **Rust** (stable toolchain) & **Cargo**
- **WebView2** (sudah tersedia di Windows 10/11)

### Perintah
```bash
# Install dependensi frontend
npm install

# Jalankan mode development (Tauri + Vite)
npm run tauri dev

# Build aplikasi release & installer NSIS
npm run tauri build

# Jalankan unit test backend Rust
cargo test --manifest-path src-tauri/Cargo.toml
```

---

## Tech Stack
- **Backend**: Rust, Tauri v2, `rusqlite` (SQLite bundled), `rust_xlsxwriter`, `sha2`, `hex`, `getrandom`
- **Frontend**: React 18, TypeScript, Tailwind CSS, Lucide Icons, Recharts
