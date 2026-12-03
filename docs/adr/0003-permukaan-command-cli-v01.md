# Permukaan command CLI `catat` v0.1

`catat` v0.1 ditujukan sebagai alat quick-capture yang cepat dipakai dari terminal. Kami memutuskan permukaan CLI v0.1 hanya mencakup `add`, `list`, dan `search`; `add` menerima `catat add <judul> [isi...]` dengan fallback ke stdin (termasuk `-`) bila isi tidak diberikan; `list` menampilkan ringkasan terbaru dulu; `search` mencari case-insensitive di judul dan isi lalu menampilkan entri yang cocok.

## Opsi yang Dipertimbangkan

- **MVP tiga command (`add`, `list`, `search`)**: menutup loop capture-retrieval inti dengan surface area kecil. Tradeoff: operasi seperti hapus/edit/tag harus dilakukan manual pada file Markdown atau ditunda.
- **Menambah `edit/open/rm/tag` di v0.1**: lebih lengkap, tapi menambah keputusan editor, konfirmasi destruktif, model metadata, dan beban implementasi untuk proyek belajar pertama.
- **`add` berbasis argumen isi wajib saja**: sederhana, tapi buruk untuk multi-baris dan rawan quoting shell.
- **`add` berbasis flag `--judul/--isi` saja**: eksplisit, tapi terlalu verbose untuk capture cepat.

## Konsekuensi

- `catat` bergantung pada format store Markdown yang stabil agar command tetap sederhana.
- Perilaku command (cara input, output, error) menjadi kontrak CLI yang perlu dijaga stabil setelah v0.1.
- Fitur pengelolaan lanjutan ditunda sampai kebutuhan nyata muncul dari pemakaian.
