# Format entri Markdown di store `catat`

Store `catat` adalah satu file Markdown tunggal yang dapat dibaca dan diedit manusia. Kami memutuskan setiap catatan direpresentasikan sebagai satu entri dengan format: heading `## <judul>`, baris `Tanggal: YYYY-MM-DD`, baris kosong, lalu isi Markdown bebas; batas entri adalah heading `## ` berikutnya di awal baris. Tanggal ditulis otomatis saat `add`, dan isi wajib.

## Opsi yang Dipertimbangkan

- **Heading `##` + baris tanggal + isi bebas**: mudah dibaca, mudah di-append, mudah diparse dengan aturan sederhana. Tradeoff: jika pengguna manual menulis `## ` di awal baris di dalam isi, parser bisa salah mengira batas entri; mitigasi v0.1 adalah mendokumentasikan agar isi memakai `###`/blok kode/indentasi.
- **Frontmatter YAML + body**: lebih terstruktur untuk metadata, tapi lebih berat untuk ditulis manual, lebih rapuh untuk parser sederhana, dan berlebihan untuk v0.1.
- **Satu blok HTML comment/marker khusus**: eksplisit untuk mesin, tapi mengurangi keterbacaan manusia.
- **JSON Lines / format mesin lain**: mudah diparse, tapi melanggar keputusan bahwa store harus Markdown yang nyaman dibaca/diedit manual.

## Konsekuensi

- Parser v0.1 dapat bekerja berbasis delimiter `## ` di awal baris, tanpa parser Markdown penuh.
- Pengguna yang mengedit manual perlu menghindari `## ` di awal baris di dalam isi catatan.
- Penambahan metadata masa depan (mis. tag) akan membutuhkan evolusi format yang hati-hati agar kompatibel dengan store lama.
