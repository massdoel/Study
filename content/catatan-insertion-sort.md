---
title: Catatan Insertion Sort
date: 2026-11-20
tags: algoritma, sorting
summary: Ringkasan cara kerja insertion sort, kode Rust-nya, dan kapan algoritma ini masih berguna.
---

Insertion sort bekerja seperti menyusun kartu di tangan: ambil satu kartu, lalu sisipkan ke posisi yang
benar di antara kartu yang sudah terurut.

Mau melihatnya bergerak? Coba [simulasi Insertion Sort](/Insert-Sorting/) dengan data buatan sendiri.

## Ide dasarnya

Bagian kiri array selalu terurut. Setiap langkah mengambil elemen berikutnya (*key*), menggeser elemen
yang lebih besar ke kanan, lalu menaruh key di celah yang terbentuk.

## Implementasi dalam Rust

```rust
fn insertion_sort(a: &mut [i32]) {
    for i in 1..a.len() {
        let key = a[i];
        let mut j = i;
        while j > 0 && a[j - 1] > key {
            a[j] = a[j - 1];
            j -= 1;
        }
        a[j] = key;
    }
}
```

## Kompleksitas

| Kasus   | Waktu  | Keterangan            |
|---------|--------|-----------------------|
| Terbaik | O(n)   | Data sudah terurut    |
| Rata-rata | O(n²) | Data acak            |
| Terburuk | O(n²) | Data terbalik         |

Memori tambahan hanya O(1) karena pengurutan dilakukan di tempat.

## Kapan dipakai?

- Data sedikit.
- Data **hampir terurut**, karena jumlah pergeserannya kecil.
- Sebagai tahap akhir pada algoritma hibrida seperti Timsort.

## Yang masih ingin saya pelajari

- [x] Cara kerja dasar
- [x] Kompleksitas waktu
- [ ] Perbandingan dengan merge sort pada data besar
