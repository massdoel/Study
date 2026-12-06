---
title: Modustock : Aplikasi Inventaris Barang Console dengan C++
date: 2026-12-06
tags: cpp, algoritma, inventaris, console
summary: Aplikasi console C++ untuk mengelola stok barang: tambah, cari, stok masuk dan keluar, hapus, dan rekap, dengan validasi input.
draft: true
---

Modustock adalah aplikasi pengelolaan inventaris barang berbasis **console** yang ditulis dengan C++. Aplikasi ini dibuat sebagai proyek UAS Algoritma dan Pemrograman. Semua data disimpan di dalam array, dan seluruh interaksi dilakukan lewat menu angka di terminal.

## Fitur

Menu utama punya 7 pilihan, ditambah 0 untuk keluar:

| Menu | Fungsi |
|---|---|
| 1 | Menampilkan daftar stok barang dalam bentuk tabel |
| 2 | Mencari barang berdasarkan kode |
| 3 | Mencatat stok barang masuk |
| 4 | Mencatat stok barang keluar |
| 5 | Menambah barang baru |
| 6 | Rekap stok (jenis, total unit, nilai, menipis, habis) |
| 7 | Menghapus barang |
| 0 | Keluar |

## Struktur Data

Data barang disimpan dalam lima array paralel dengan kapasitas maksimal 50 barang. Indeks yang sama di semua array merujuk ke barang yang sama.

```cpp
const int MAKS = 50;
string kodeBrg[MAKS];
string namaBrg[MAKS];
int stokBrg[MAKS];
int batasMin[MAKS];
int hargaBrg[MAKS];
int jumlahBarang = 0;
```

Variabel `jumlahBarang` mencatat berapa slot yang sedang terpakai. Saat program mulai, `isiDataAwal()` mengisi 5 produk contoh (MDS01 sampai MDS05).

## Fungsi-Fungsi Penting

### Pencarian barang

Kode barang selalu diubah ke huruf besar lebih dulu, jadi `mds01` dan `MDS01` dianggap sama. Pencarian dilakukan secara linear, dan fungsi mengembalikan `-1` jika kode tidak ditemukan.

```cpp
int cariBarang(string kode) {
    kode = keHurufBesar(kode);
    for (int i = 0; i < jumlahBarang; i++) {
        if (kodeBrg[i] == kode) return i;
    }
    return -1;
}
```

### Status stok

Status ditentukan dari stok dan batas minimal tiap barang:

- **HABIS**: stok sama dengan 0.
- **MENIPIS**: stok lebih dari 0 tetapi tidak melebihi batas minimal.
- **AMAN**: stok di atas batas minimal.

```cpp
string statusStok(int stok, int minimal) {
    if (stok == 0) return "HABIS";
    else if (stok <= minimal) return "MENIPIS";
    else return "AMAN";
}
```

### Validasi input angka

Fungsi `bacaAngka()` terus meminta input sampai pengguna memasukkan angka dalam rentang yang valid. Input huruf atau angka di luar rentang tidak membuat program error, tetapi hanya memunculkan pesan dan meminta input lagi.

```cpp
int bacaAngka(string pesan, int minVal, int maxVal) {
    int x;
    while (true) {
        cout << pesan;
        if (cin >> x && x >= minVal && x <= maxVal) {
            cin.ignore(numeric_limits<streamsize>::max(), '\n');
            return x;
        }
        cin.clear();
        cin.ignore(numeric_limits<streamsize>::max(), '\n');
        cout << "  [!] Input tidak valid. Masukkan angka " << minVal
             << " - " << maxVal << ".\n";
    }
}
```

### Aturan stok keluar

Stok keluar ditolak jika jumlahnya melebihi stok yang tersedia. Jika setelah pengurangan stok sudah sama dengan atau di bawah batas minimal, program menampilkan peringatan.

### Aturan hapus barang

Barang hanya boleh dihapus jika stoknya sudah **0**, dan pengguna diminta konfirmasi `y/n`. Setelah dihapus, semua data di belakangnya digeser satu posisi ke kiri agar tidak ada slot kosong di tengah array.

```cpp
for (int i = idx; i < jumlahBarang - 1; i++) {
    kodeBrg[i] = kodeBrg[i + 1];
    namaBrg[i] = namaBrg[i + 1];
    stokBrg[i] = stokBrg[i + 1];
    batasMin[i] = batasMin[i + 1];
    hargaBrg[i] = hargaBrg[i + 1];
}
jumlahBarang--;
```

## Data Awal dan Contoh Rekap

| Kode | Nama | Stok | Harga | Status |
|---|---|---|---|---|
| MDS01 | Minyak Herbal Sinergi | 4 | 37.300 | MENIPIS |
| MDS02 | Magafit | 33 | 95.000 | AMAN |
| MDS03 | Pasta Gigi Herbal | 21 | 20.000 | AMAN |
| MDS04 | Spirulina | 0 | 90.000 | HABIS |
| MDS05 | Madu Habbat | 9 | 130.000 | AMAN |

Dengan data ini, menu **Rekap** akan menampilkan: 5 jenis barang, 67 unit stok, nilai stok Rp4.874.200, 1 barang menipis, dan 1 barang habis. Nilai stok dihitung dari jumlah stok dikali harga satuan tiap barang, dijumlahkan, memakai `long long` supaya aman dari overflow.

## Cara Menjalankan

Kompilasi dengan g++, lalu jalankan hasilnya:

```bash
g++ modustock.cpp -o modustock
.\modustock
```

Di Linux atau macOS, jalankan dengan `./modustock`.

## Keterbatasan dan Ide Pengembangan

- **Data tidak permanen.** Semua perubahan hilang saat program ditutup. Pengembangan berikutnya bisa menyimpan data ke file teks atau CSV.
- **Kapasitas tetap 50 barang**, karena memakai array statis. `vector` atau `struct` bisa membuatnya lebih fleksibel dan lebih rapi daripada lima array paralel.
- **Belum ada menu edit.** Nama, harga, dan batas minimal stok belum bisa diubah setelah barang ditambahkan.
- **Pencarian hanya berdasarkan kode**, belum berdasarkan nama.
- **Belum ada riwayat transaksi** untuk stok masuk dan keluar.
