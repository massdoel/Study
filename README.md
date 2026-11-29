# Learning Notes — platform catatan belajar

Tulis catatan dalam **Markdown**, situs menampilkannya seperti blog (arsip, pencarian, tag, daftar isi,
waktu baca), lalu diterbitkan otomatis ke GitHub Pages. Dibangun dengan Rust (Axum) tanpa framework
frontend, bertema Liquid Glass (dark/light).

Simulasi interaktif (Insertion Sort, Bubble Sort) tetap ada di menu **MyLearn**, dan catatan bisa
menautkan atau menyematkan widget HTML sendiri.

## Alur kerja menulis

```bash
cd system
cargo run --bin new-post -- "Judul Catatan"    # membuat content/judul-catatan.md (draft)
cargo run                                      # http://localhost:3000/blog/  (refresh setelah simpan)
```

1. Edit file di `content/`. Format:

   ```markdown
   ---
   title: Judul Catatan
   date: 2026-11-27
   tags: algoritma, rust
   summary: Ringkasan satu kalimat (opsional)
   draft: true
   ---
   Isi catatan dalam Markdown...
   ```
2. Ubah `draft: true` → `draft: false` saat siap terbit (draf hanya tampil di komputer lokal).
3. `git push` ke branch `main` → GitHub Actions membangun & menerbitkan.

Nama file = alamat URL (`belajar-rust.md` → `/blog/belajar-rust/`).
Gambar: taruh di `content/assets/`, panggil dengan `![alt](/assets/foto.png)`.
Link yang diawali `/` otomatis diberi nama repo saat di-deploy.

## Yang didukung di Markdown

Judul, **tebal**, *miring*, ~~coret~~, kode (dengan tombol Salin), tabel, kutipan, daftar,
checklist `- [ ]`, catatan kaki, gambar, dan **HTML mentah** (untuk widget/embed). Lihat
`content/cheatsheet-markdown.md`.

## Deploy ke GitHub Pages

1. Push ke GitHub (branch `main`).
2. Settings → Pages → Source: **GitHub Actions**.
3. Di `.github/workflows/deploy-pages.yml` ubah `BASE_PATH: /Learning/` sesuai **nama repo** kamu
   (atau `/` bila memakai domain sendiri / repo `username.github.io`).

Build manual: `cd system && BASE_PATH=/NamaRepo/ cargo run --bin build-static --release` → hasil di `system/docs/`.

## Peta kode

```
content/                  ← TULISANMU (*.md) + assets/
system/src/
├── content.rs            front matter, Markdown → HTML, daftar isi, tanggal
├── main.rs               dev server Axum (membaca content/ di tiap request)
├── build_static.rs       menulis semua halaman ke docs/ (draf dilewati)
├── new_post.rs           perintah `new-post`
├── lib.rs                base_path() dari env BASE_PATH
└── pages/
    ├── layout.rs         token CSS Liquid Glass, navbar, loader, tema, footer
    ├── blog.rs           arsip (cari + filter tag) & halaman artikel (tipografi, TOC, prev/next)
    ├── home.rs about.rs mylearn.rs
    ├── sim.rs            engine simulasi sorting bersama
    └── insert_sorting.rs bubble_sorting.rs
```

## Memodifikasi tampilan & fitur

| Ingin mengubah… | Edit |
|---|---|
| Warna, radius, blur kaca | `layout.rs` → `[data-theme="dark"]` / `"light"` |
| Nama di footer | `AUTHOR` di `layout.rs` |
| Tipografi artikel (ukuran, lebar baris) | `POST_CSS` → `.prose` di `blog.rs` |
| Kartu catatan | `post_card()` di `blog.rs` |
| Zona waktu tanggal otomatis | `UTC_OFFSET_HOURS` di `content.rs` |
| Menu navigasi | `SHELL` di `layout.rs` |

## Ide pengembangan (urut dari mudah)

1. **Syntax highlighting** — muat highlight.js dari CDN di `post_html()`.
2. **RSS / sitemap** — tulis `feed.xml` di `build_static.rs` dari daftar `posts`.
3. **Halaman per-tag** (`/tags/<tag>/`) dan **seri/kategori** (kolom `series:` di front matter).
4. **Komentar** — sematkan giscus (GitHub Discussions) di bawah artikel.
5. **Pencarian teks penuh** — bangun `search.json` saat build dan cari di klien.
6. **Domain sendiri** — `BASE_PATH=/` + file `CNAME`.
7. **Tambah simulasi baru** — salin `bubble_sorting.rs`, daftarkan di `mod.rs`, `main.rs`,
   `build_static.rs`, dan satu entri di `TOPICS` (`mylearn.rs`).
