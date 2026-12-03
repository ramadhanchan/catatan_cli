# Store `catat` sebagai satu file Markdown tunggal

`catat` v0.1 adalah alat quick-capture untuk snippet/catatan kecil. Kami memutuskan menyimpan seluruh catatan dalam satu file Markdown tunggal (default `~/.local/share/catat/catatan.md`, bisa dioverride lewat `CATAT_FILE` atau flag global `--file`) karena model ini paling sederhana untuk ditulis, dibaca manusia, dicari, dan tetap kompatibel dengan pengeditan manual.

## Opsi yang Dipertimbangkan

- **Satu file Markdown tunggal**: sederhana, append-friendly, mudah dibuka di editor, cocok untuk volume catatan kecil. Tradeoff: file bisa panjang dan edit manual harus menjaga struktur.
- **Satu file per catatan**: isolasi bersih, tapi menambah overhead penamaan file, parsing, dan manajemen untuk capture cepat.
- **Satu file per topik/tag**: kompromi organisasi, tapi memaksa konsep topik/tag menjadi bagian model data sejak awal dan menaikkan kompleksitas v0.1.
- **Mengelola catatan Markdown yang sudah ada di `~/Dokumen/`**: nyambung dengan arsip studi, tapi formatnya heterogen dan membuat parsing/penulisan v0.1 rapuh.

## Konsekuensi

- Format Markdown `catat` harus cukup terstruktur agar tool bisa parse/list/search, tapi tetap nyaman dibaca dan diedit manual.
- `catat` v0.1 tidak bertanggung jawab atas catatan studi terstruktur yang sudah ada; itu tetap alur manual.
- Resolusi path store harus konsisten dan terdokumentasi: `--file` > `CATAT_FILE` > default.
