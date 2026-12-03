Status: ready-for-agent

# Spec: `catat` v0.1

## Problem Statement

Saya sering menemukan snippet command, pengingat kecil, atau potongan pola CLI yang berguna saat sedang belajar atau bekerja di terminal. Kalau saya harus membuka editor, mencari file catatan yang tepat, lalu menulis catatan terstruktur, momen tangkap cepatnya lewat. Di sisi lain, catatan studi panjang di `~/Dokumen/` tetap penting dan ingin saya kelola manual seperti biasa. Saya butuh cara cepat untuk menyimpan dan menemukan kembali **Catatan** kecil dari terminal, tanpa mengganggu alur catatan Markdown yang sudah ada.

## Solution

Bangun CLI tool Rust bernama `catat` untuk alur **Quick-capture** v0.1. `catat` menyimpan **Catatan** ke satu **Store** Markdown tunggal milik `catat`, dengan format **Entri** yang dapat dibaca manusia dan diedit manual. v0.1 menyediakan tiga command: `add` untuk menyimpan catatan, `list` untuk melihat ringkasan terbaru dulu, dan `search` untuk mencari kata secara case-insensitive di judul dan isi. Lokasi **Store** ditentukan lewat **Resolusi path store** (`--file` > `CATAT_FILE` > default `~/.local/share/catat/catatan.md`).

## User Stories

1. Sebagai pengguna CLI, saya ingin menjalankan tool bernama `catat`, supaya saya punya command yang pendek dan jelas untuk menangkap catatan cepat.
2. Sebagai pengguna CLI, saya ingin `catat` menjadi tool shell-agnostic, supaya saya bisa memakainya dari fish, bash, atau shell lain tanpa perilaku khusus shell.
3. Sebagai pengguna CLI, saya ingin pesan bantuan, output sukses, dan pesan error `catat` memakai Bahasa Indonesia baku yang simpel, supaya mudah saya pahami.
4. Sebagai pengguna yang sedang belajar Rust, saya ingin scope v0.1 kecil tapi berguna nyata, supaya saya bisa menyelesaikan tool pertama yang benar-benar saya pakai.
5. Sebagai pengguna, saya ingin `catat` fokus ke **Quick-capture** snippet/catatan kecil, supaya saya tidak perlu memakai alur berat untuk hal kecil.
6. Sebagai pengguna, saya ingin catatan studi panjang di `~/Dokumen/` tetap dikelola manual, supaya `catat` tidak merusak atau menganggap semua Markdown pribadi sebagai miliknya.
7. Sebagai pengguna, saya ingin menyimpan **Catatan** dengan `catat add <judul> <isi>`, supaya saya bisa menangkap satu catatan satu baris dengan cepat.
8. Sebagai pengguna, saya ingin `catat add <judul> [isi...]` menggabungkan argumen isi menjadi satu isi, supaya saya tidak harus terlalu banyak memikirkan quoting shell untuk catatan sederhana.
9. Sebagai pengguna, saya ingin `catat add <judul>` membaca isi dari stdin ketika argumen isi tidak diberikan, supaya saya bisa memasukkan catatan multi-baris atau hasil pipa.
10. Sebagai pengguna, saya ingin `catat add <judul> -` secara eksplisit membaca isi dari stdin, supaya maksud input saya jelas.
11. Sebagai pengguna, saya ingin `catat add` memberi error yang jelas saat stdin adalah TTY dan isi tidak diberikan, supaya saya tahu cara memakai command dengan benar.
12. Sebagai pengguna, saya ingin `catat add` menolak judul kosong atau hanya whitespace, supaya **Entri** yang tersimpan tetap bermakna.
13. Sebagai pengguna, saya ingin `catat add` menolak isi kosong atau hanya whitespace, supaya tidak ada **Catatan** kosong yang tidak berguna.
14. Sebagai pengguna, saya ingin judul **Catatan** yang duplikat tetap diizinkan, supaya capture cepat tidak terganggu oleh validasi yang terlalu ketat.
15. Sebagai pengguna, saya ingin **Catatan** baru di-append ke **Store**, supaya perilaku penyimpanan sederhana dan tidak destruktif.
16. Sebagai pengguna, saya ingin setiap **Entri** memiliki tanggal `YYYY-MM-DD` otomatis saat ditambahkan, supaya saya tahu kapan catatan ditangkap.
17. Sebagai pengguna, saya ingin tanggal memakai tanggal lokal mesin, supaya waktu catatan sesuai konteks saya.
18. Sebagai pengguna, saya ingin **Store** menjadi satu file Markdown tunggal, supaya datanya sederhana, mudah dibackup, dan mudah dibuka.
19. Sebagai pengguna, saya ingin **Store** default berada di `~/.local/share/catat/catatan.md`, supaya lokasi data tool jelas dan tidak mengotori folder proyek.
20. Sebagai pengguna, saya ingin bisa mengoverride lokasi **Store** lewat env var `CATAT_FILE`, supaya saya bisa mengarahkan `catat` ke file pilihan saya, misalnya di `~/Dokumen/`.
21. Sebagai pengguna, saya ingin bisa mengoverride lokasi **Store** lewat flag global `--file <path>`, supaya saya bisa memilih file store per pemanggilan command.
22. Sebagai pengguna, saya ingin **Resolusi path store** mengikuti urutan `--file` > `CATAT_FILE` > default, supaya perilaku override mudah diprediksi.
23. Sebagai pengguna, saya ingin `catat add` membuat direktori induk dan file **Store** secara otomatis bila belum ada, supaya saya bisa langsung menangkap catatan pertama tanpa setup manual.
24. Sebagai pengguna, saya ingin `catat list` menampilkan ringkasan semua **Catatan** saat store ada, supaya saya bisa melihat apa yang pernah saya simpan.
25. Sebagai pengguna, saya ingin `catat list` menampilkan ringkasan dalam bentuk tanggal dan judul, supaya hasilnya mudah discan cepat.
26. Sebagai pengguna, saya ingin `catat list` mengurutkan **Catatan** terbaru dulu, supaya catatan yang baru saya tangkap mudah ditemukan.
27. Sebagai pengguna, saya ingin `catat list` memberi hasil kosong yang ramah saat **Store** belum ada, supaya keadaan kosong bukan error yang menakutkan.
28. Sebagai pengguna, saya ingin `catat search <kata>` mencari secara case-insensitive, supaya saya tidak perlu mengingat kapitalisasi kata.
29. Sebagai pengguna, saya ingin `catat search <kata>` mencari di judul dan isi **Catatan**, supaya saya tetap bisa menemukan catatan meski lupa judul pastinya.
30. Sebagai pengguna, saya ingin `catat search <kata>` menampilkan **Entri** yang cocok dengan jelas, supaya saya bisa langsung membaca konteks catatan yang ditemukan.
31. Sebagai pengguna, saya ingin `catat search` memberi error saat kata pencarian kosong atau hanya whitespace, supaya command tidak menampilkan semua catatan secara tidak sengaja.
32. Sebagai pengguna, saya ingin `catat search` memberi hasil kosong yang ramah saat tidak ada **Catatan** yang cocok, supaya saya tahu pencarian berhasil dijalankan tetapi tidak ada hasil.
33. Sebagai pengguna, saya ingin `catat search` memberi hasil kosong yang ramah saat **Store** belum ada, supaya perilakunya konsisten dan tidak crash.
34. Sebagai pengguna, saya ingin **Entri** memakai format Markdown sederhana dengan heading `## <judul>`, baris `Tanggal: YYYY-MM-DD`, baris kosong, dan isi bebas, supaya catatan mudah dibaca manusia.
35. Sebagai pengguna, saya ingin batas **Entri** ditentukan oleh heading `## ` berikutnya di awal baris, supaya formatnya sederhana dan dapat diparse secara konsisten.
36. Sebagai pengguna, saya ingin isi **Catatan** tetap Markdown bebas, supaya saya bisa menyimpan command, blok kode, atau teks multi-baris.
37. Sebagai pengguna, saya ingin **Store** tetap bisa diedit manual di editor, supaya `catat` melengkapi workflow saya, bukan menggantikannya.
38. Sebagai pengguna, saya ingin perilaku error I/O atau path tidak valid dijelaskan dengan jelas dan exit code non-zero, supaya saya bisa memperbaiki masalahnya.
39. Sebagai pengguna, saya ingin command yang berhasil mengembalikan exit code 0, termasuk kondisi kosong yang valid seperti `list`/`search` tanpa hasil pada store kosong, supaya scripting/perilaku CLI dapat diprediksi.
40. Sebagai pengguna, saya ingin dokumentasi pemakaian dasar `catat` menjelaskan contoh `add`, `list`, `search`, serta override `--file`/`CATAT_FILE`, supaya saya bisa mulai memakai tool dengan cepat.

## Implementation Decisions

- **Ruang lingkup v0.1**: `catat` adalah CLI Rust untuk **Quick-capture** **Catatan** kecil. Command yang masuk v0.1 hanya `add`, `list`, dan `search`, sesuai ADR permukaan command CLI v0.1.
- **Bukan pengelola arsip studi**: `catat` v0.1 tidak membaca, mengindeks, atau memodifikasi catatan studi terstruktur yang sudah ada di `~/Dokumen/` kecuali pengguna secara eksplisit menunjuk file tersebut lewat **Resolusi path store**. Catatan studi panjang tetap alur manual.
- **Bahasa dan UX CLI**: pesan bantuan/output/error memakai Bahasa Indonesia baku yang simpel. Command, subcommand, dan flag tetap mengikuti idiom CLI biasa. Tool harus shell-agnostic.
- **Model data**: domain utama adalah **Catatan**, **Store**, **Entri**, dan **Resolusi path store** sesuai `GLOSSARY.md`. Satu **Store** berisi banyak **Entri**.
- **Store**: satu file Markdown tunggal milik `catat`, sesuai ADR 0001. Default `~/.local/share/catat/catatan.md`. Override lewat `CATAT_FILE` dan flag global `--file <path>`, dengan prioritas `--file` > `CATAT_FILE` > default.
- **Format Entri**: sesuai ADR 0002. Setiap **Entri** ditulis sebagai:
  - `## <judul>`
  - `Tanggal: YYYY-MM-DD`
  - baris kosong
  - isi Markdown bebas
  Batas **Entri** adalah heading `## ` berikutnya di awal baris. Tanggal otomatis saat `add` dan memakai tanggal lokal mesin. Isi wajib.
- **Perilaku `add`**: bentuk `catat add <judul> [isi...]`. Jika argumen isi ada, seluruh argumen isi digabung menjadi isi catatan. Jika argumen isi tidak ada, `catat` membaca isi dari stdin. Token `-` sebagai isi berarti baca stdin secara eksplisit. Jika stdin TTY dan isi tidak tersedia, command gagal dengan pesan pemakaian yang jelas. Judul/isi kosong atau whitespace saja ditolak. Judul duplikat diizinkan. **Entri** baru di-append.
- **Pembuatan store**: `add` membuat direktori induk dan file **Store** bila belum ada. `list` dan `search` tidak boleh crash saat store belum ada; kondisi ini diperlakukan sebagai hasil kosong yang ramah.
- **Perilaku `list`**: menampilkan ringkasan semua **Catatan** sebagai `tanggal | judul` (atau format ringkas setara yang mudah discan), diurutkan terbaru dulu. Output harus stabil dan mudah dibaca.
- **Perilaku `search`**: menerima `<kata>` wajib. Pencarian case-insensitive pada judul dan isi **Entri**. Hasil menampilkan **Entri** yang cocok dengan jelas. Query kosong/whitespace ditolak dengan error.
- **Error dan exit code**: error pemakaian, path tidak valid, kegagalan I/O, input tidak valid, atau query kosong mengembalikan exit code non-zero dengan pesan Bahasa Indonesia baku yang jelas. Operasi sukses mengembalikan exit code 0, termasuk `list`/`search` yang tidak menemukan hasil dalam kondisi valid.
- **Arah teknis Rust**: gunakan `clap` (derive) untuk parsing CLI, `anyhow` untuk error aplikasi yang ergonomis, dan stdlib untuk file/path/env/I/O. Crate tanggal ringan boleh dipakai untuk tanggal lokal `YYYY-MM-DD`. Hindari DB, config file kompleks, regex crate, dan full-text index di v0.1.
- **Struktur modul**: jaga struktur kecil dan bisa dipelajari. Pemisahan yang masuk akal adalah lapisan CLI/wiring, model **Entri**, resolusi path **Store**, dan operasi baca/tulis/parse/search **Store**. Jangan over-engineer.
- **Distribusi lokal**: v0.1 cukup didukung lewat `cargo run -- ...` selama pengembangan dan `cargo install --path .` untuk pemasangan lokal.

## Testing Decisions

- **Apa itu tes yang baik**: tes harus memverifikasi perilaku eksternal yang terlihat pengguna, bukan detail implementasi internal. Tes tidak boleh rapuh terhadap refactor nama fungsi/modul selama kontrak CLI dan format **Store** tetap benar. Tes harus menentukan input, kondisi awal store, dan hasil yang diharapkan: exit code, stdout/stderr yang relevan, serta isi/perubahan file store bila memang bagian dari kontrak.
- **Seam utama**: satu seam tertinggi adalah perilaku CLI `catat` secara end-to-end. Tes menjalankan binary/command `catat` dengan argumen, flag global `--file`, env `CATAT_FILE`, dan stdin bila diperlukan, pada direktori sementara yang terisolasi.
- **Perilaku yang dicakup seam CLI**:
  - **Resolusi path store**: prioritas `--file` > `CATAT_FILE` > default; perilaku path yang dapat dipakai.
  - **`add`**: menambah **Entri** dengan argumen isi, argumen multi-kata, stdin, dan token `-`; membuat parent dir/file store bila belum ada; menolak judul/isi kosong; mengizinkan judul duplikat; menulis format **Entri** yang benar dengan tanggal lokal.
  - **`list`**: menampilkan ringkasan tanggal+judul, urutan terbaru dulu; store kosong/belum ada memberi hasil kosong ramah dan exit 0.
  - **`search`**: case-insensitive, cocok di judul dan isi; menampilkan **Entri** cocok; query kosong error; tidak ada hasil/store belum ada memberi hasil kosong ramah dan exit 0.
  - **Error**: path tidak valid/I-O bermasalah menghasilkan pesan jelas dan exit non-zero.
- **Modul yang diuji**: logika inti resolusi path **Store**, serialisasi/parsing **Entri**, operasi store (baca/append/list/search), dan wiring CLI. Unit test boleh fokus ke parser/formatter/resolver/store operations; integration test CLI melindungi kontrak perilaku pengguna.
- **Prior art**: belum ada test suite Rust di repo ini. Prior art yang relevan adalah pola CLI Rust umum: unit test untuk logika murni, dan integration test proses CLI dengan direktori sementara untuk memverifikasi stdout/stderr/exit code/file output. Tes harus tetap kecil dan sesuai proyek belajar pertama.

## Out of Scope

- Command `edit`, `open`, `rm`, `tag`, `rename`, `export`, `import`, atau sinkronisasi.
- Mengelola, mengimpor, atau mengindeks catatan Markdown yang sudah ada di `~/Dokumen/` sebagai arsip bawaan.
- Database, daemon, service background, TUI, GUI, atau web UI.
- Config file khusus, frontmatter YAML wajib, metadata kompleks, atau full-text search engine.
- Multi-file store, satu file per catatan, atau satu file per topik.
- Shell completion, integrasi editor, plugin, atau telemetry.
- Enkripsi, sinkronisasi cloud, multi-user, atau kontrol akses.

## Further Notes

- **Keputusan yang sudah di-ADR-kan**: ADR 0001 (model **Store** satu file Markdown), ADR 0002 (format **Entri** Markdown), ADR 0003 (permukaan command CLI v0.1).
- **Risiko format manual**: karena **Store** bisa diedit manual, pengguna bisa menulis `## ` di awal baris di dalam isi dan membingungkan parser v0.1. Mitigasi v0.1 adalah mendokumentasikan batasan ini; parser Markdown penuh tidak termasuk scope.
- **Tanggal lokal**: pengujian tanggal perlu strategi yang deterministik, misalnya dengan mengontrol sumber tanggal lewat abstraksi kecil atau seam test yang dapat diprediksi, tanpa mengubah kontrak pengguna bahwa tanggal default adalah tanggal lokal.
- **Lokasi publish**: spec ini dipublikasikan sebagai file lokal sesuai issue tracker proyek: `.scratch/catat-v01/spec.md`.
