---
title: Selamat Datang di Catatan Saya
date: 2026-11-27
tags: umum, panduan
summary: Cara kerja situs ini dan cara menambah catatan baru hanya dengan menulis satu file Markdown.
---

Situs ini adalah tempat saya mendokumentasikan proses belajar. Setiap catatan adalah **satu file Markdown**
di folder `content/`. Tidak ada database dan tidak ada panel admin.

## Cara menulis catatan

1. Buat file baru, cukup dengan perintah:

   ```bash
   cd system
   cargo run --bin new-post -- "Judul Catatan Saya"
   ```

2. Buka file yang dihasilkan di `content/`, lalu tulis isinya.
3. Jalankan `cargo run`, buka `http://localhost:3000/blog/`, dan refresh setiap selesai menyimpan.
4. Ubah `draft: true` menjadi `draft: false` saat catatan siap terbit.
5. `git push` — GitHub Actions akan membangun dan menerbitkan situsnya.

## Front matter

Bagian di antara dua garis `---` di atas isi catatan disebut *front matter*:

| Kolom     | Fungsi                                              |
|-----------|-----------------------------------------------------|
| `title`   | Judul catatan                                       |
| `date`    | Tanggal terbit, format `YYYY-MM-DD`                 |
| `tags`    | Topik, dipisah koma                                 |
| `summary` | Ringkasan di kartu (kalau kosong, diambil otomatis) |
| `draft`   | `true` = hanya tampil di komputer lokal             |

## Gambar

Taruh gambar di `content/assets/`, lalu panggil dengan `![deskripsi](/assets/nama-file.png)`.
Awalan `/` otomatis disesuaikan dengan nama repo saat di-deploy.

> Nama file catatan (tanpa `.md`) menjadi alamat URL-nya. Jadi `belajar-rust.md` tampil di `/blog/belajar-rust/`.
