export const APP_VERSION = "2.2.1";

export interface ChangelogEntry {
  version: string;
  date: string;
  title: string;
  items: string[];
}

export const CHANGELOG_ENTRIES: ChangelogEntry[] = [
  {
    version: "2.2.1",
    date: "18 Des 2026",
    title: "Perbaikan Tampilan Kolom PIN Login",
    items: [
      "Memperbaiki jarak huruf placeholder pada kolom PIN Login agar rapi dan tidak terpotong.",
    ],
  },
  {
    version: "2.2.0",
    date: "18 Des 2026",
    title: "Pop-up Changelog & Pita Tag Dashboard",
    items: [
      "Pop-up changelog otomatis muncul setiap kali aplikasi diperbarui ke versi baru.",
      "Tombol 'Simpan ke Pita Dashboard' untuk menyematkan pita tag changelog di halaman Dashboard.",
      "Pita tag ringkas di Dashboard untuk membuka ulang changelog kapan saja atau melepasnya.",
    ],
  },
  {
    version: "2.1.3",
    date: "18 Des 2026",
    title: "Perbaikan Scroll Tabel & Halaman Laporan",
    items: [
      "Memperbaiki scroll mouse di atas tabel pada seluruh menu transaksi agar menerus ke halaman utama.",
      "Menghapus tombol duplikat impor database lama di halaman Laporan & Database.",
    ],
  },
  {
    version: "2.1.2",
    date: "18 Des 2026",
    title: "Silent Auto-Update (/S)",
    items: [
      "Pembaruan aplikasi berjalan silent di latar belakang tanpa dialog uninstall dan otomatis membuka ulang aplikasi.",
    ],
  },
  {
    version: "2.1.1",
    date: "18 Des 2026",
    title: "Tampilan PDF Baru & Pemilih Proyek Ekspor",
    items: [
      "Ekspor PDF kini menampilkan Nama Pembeli, rincian item PO, serta tabel ber-header navy.",
      "Menambahkan dropdown pilihan proyek (Semua Proyek atau proyek tertentu) sebelum ekspor PDF & Excel.",
    ],
  },
  {
    version: "2.1.0",
    date: "18 Des 2026",
    title: "Sistem Auto-Update Terintegrasi",
    items: [
      "Deteksi rilis terbaru otomatis dari GitHub Releases dengan backup database sebelum update.",
    ],
  },
  {
    version: "2.0.0",
    date: "18 Des 2026",
    title: "FranzReport Hardening, Auth PIN & Tamper-Proof DB",
    items: [
      "Login PIN (PBKDF2-HMAC-SHA256), Profil Akun, dan Manajemen Akun khusus Developer.",
      "Database anti-modifikasi (HMAC-SHA256) & Log Aktivitas permanen.",
      "Ekspor PDF & Excel ber-watermark permanen dengan metadata lengkap.",
      "UI ringan tanpa animasi, logo vektor baru, dan sidebar yang diperbaiki.",
    ],
  },
];
