//! Buat file catatan baru:  cargo run --bin new-post -- "Judul Catatan"
use learning_notes::content::{content_dir, slugify, today};
use std::fs;

fn main() {
    let title = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if title.trim().is_empty() {
        eprintln!("Pemakaian: cargo run --bin new-post -- \"Judul Catatan\"");
        std::process::exit(1);
    }
    let slug = slugify(&title);
    let dir = content_dir();
    fs::create_dir_all(&dir).expect("gagal membuat folder content");
    let path = dir.join(format!("{slug}.md"));
    if path.exists() {
        eprintln!("Sudah ada: {}", path.display());
        std::process::exit(1);
    }
    let (y, m, d) = today();
    let text = format!(
        "---\ntitle: {title}\ndate: {y:04}-{m:02}-{d:02}\ntags: catatan\nsummary: Tulis ringkasan satu kalimat di sini.\ndraft: true\n---\n\n## Pendahuluan\n\nMulai menulis di sini.\n"
    );
    fs::write(&path, text).expect("gagal menulis file");
    println!(
        "Dibuat: {}  (draft: true — ubah jadi false saat siap terbit)",
        path.display()
    );
}
