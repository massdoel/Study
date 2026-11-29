---
title: Contekan Markdown untuk Catatan
date: 2026-11-15
tags: umum, panduan
summary: Semua format yang didukung di situs ini, lengkap dengan contoh yang bisa disalin.
---

Halaman ini sekaligus tes tampilan. Semua yang ada di sini bisa kamu pakai di catatanmu.

## Teks

Teks bisa **tebal**, *miring*, ~~dicoret~~, atau `kode satu baris`. Tautan ditulis
seperti [dokumentasi Rust](https://doc.rust-lang.org/book/).

### Kutipan

> Menulis adalah cara paling jujur untuk mengetahui apakah kita benar-benar paham.

### Daftar

- Poin pertama
- Poin kedua
  - Poin bersarang

1. Langkah satu
2. Langkah dua

## Kode

```python
def faktorial(n):
    return 1 if n <= 1 else n * faktorial(n - 1)

print(faktorial(5))  # 120
```

Setiap blok kode punya tombol **Salin** di pojok kanan atas.

## Tabel

| Struktur data | Akses | Sisip |
|---------------|-------|-------|
| Array         | O(1)  | O(n)  |
| Linked list   | O(n)  | O(1)  |

## HTML mentah dan widget

HTML bisa ditulis langsung di dalam catatan, misalnya untuk widget kecil interaktif:

<div style="padding:16px;border-radius:14px;border:1px solid var(--glass-border);background:var(--glass-bg)">
  <button class="btn-primary" onclick="var o=document.getElementById('hit'); o.textContent=Number(o.textContent)+1">Klik saya</button>
  &nbsp; Jumlah klik: <strong id="hit">0</strong>
</div>

## Catatan kaki

Footnote juga didukung.[^1]

[^1]: Seperti ini — muncul di bagian bawah catatan.
