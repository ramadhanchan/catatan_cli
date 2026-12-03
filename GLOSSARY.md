# catat

Glosarium istilah domain untuk CLI tool `catat`: alat quick-capture dan pencarian catatan kecil dari terminal, dengan penyimpanan Markdown yang dapat dibaca manusia.

## Bahasa

**Catatan**:
Satu entri snippet/pengingat kecil yang disimpan oleh `catat`. Catatan studi terstruktur yang sudah ada di `~/Dokumen/` bukan **Catatan** yang dikelola `catat` pada v0.1.
_Avoid_: note database record, dokumen studi panjang

**Store**:
Satu file Markdown tunggal milik `catat` yang berisi seluruh **Catatan**. Default-nya `~/.local/share/catat/catatan.md`.
_Avoid_: database, folder catatan per topik, kumpulan file catatan yang sudah ada

**Resolusi path store**:
Urutan penentuan lokasi **Store**: flag global `--file <path>` menang atas env var `CATAT_FILE`, yang menang atas path default.
_Avoid_: hardcode path, config file wajib

**Entri**:
Representasi satu **Catatan** di dalam **Store**. Formatnya: heading `## <judul>`, baris `Tanggal: YYYY-MM-DD`, baris kosong, lalu isi Markdown bebas.
_Avoid_: frontmatter YAML wajib, JSON record

**Quick-capture**:
Alur penggunaan utama `catat` v0.1: menyimpan snippet/catatan kecil dengan cepat dari terminal, lalu menemukannya kembali lewat `list`/`search`.
_Avoid_: sistem manajemen pengetahuan penuh, pengelola seluruh arsip catatan studi
