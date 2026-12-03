# catat

CLI sederhana untuk **quick-capture** catatan/snippet kecil dari terminal. Data disimpan sebagai Markdown biasa yang tetap bisa dibuka dan diedit manual.

## Prasyarat

- Rust toolchain (`cargo`, `rustc`) via `rustup`

## Cara pakai

Jalankan dari repo ini:

```bash
cargo run -- add "grep case-insensitive" "grep -i 'teks' file.txt"
cargo run -- list
cargo run -- search "grep"
```

Baca isi dari stdin (multi-baris / pipe):

```bash
echo "isi catatan" | cargo run -- add "judul"
printf "baris1\nbaris2\n" | cargo run -- add "catatan multi-baris"
```

Gunakan file store tertentu:

```bash
cargo run -- --file ./catatan.md add "judul" "isi"
CATAT_FILE=./catatan.md cargo run -- list
```

## Resolusi path store

Urutan prioritas lokasi store:

1. `--file <PATH>`
2. Environment variable `CATAT_FILE`
3. Default: `~/.local/share/catat/catatan.md`

## Format store

Setiap entri disimpan sebagai Markdown:

```md
## <judul>
Tanggal: YYYY-MM-DD

<isi>
```

Batas entri adalah heading `## ` di awal baris. Jika mengedit manual, hindari menulis `## ` di awal baris di dalam isi catatan.

## Perilaku v0.1

- Command: `add`, `list`, `search`
- `add` menolak judul/isi kosong, mengizinkan judul duplikat, dan membuat store/parent dir otomatis bila belum ada
- `list` menampilkan ringkasan `tanggal | judul`, terbaru dulu
- `search` case-insensitive di judul dan isi
- `list`/`search` pada store kosong/belum ada memberi pesan ramah dan exit code 0
- Error pemakaian/I-O mengembalikan exit code non-zero

## Pengembangan

```bash
cargo test
cargo install --path .
```
