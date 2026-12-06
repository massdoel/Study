use super::layout::layout;
use crate::base_path;
use axum::response::Html;

pub struct Topic {
    pub category: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub path: &'static str, // tanpa slash di depan, contoh "Insert-Sorting/"
    pub tag: &'static str,
}

/// Tambah topik baru = tambah satu entri di sini (otomatis tampil di Beranda & MyLearn).
pub const TOPICS: &[Topic] = &[
    Topic {
        category: "Algoritma / Sorting",
        title: "Insertion Sort",
        desc: "Visualisasi animasi proses pengurutan data dengan prinsip insertion sort, dilengkapi simulasi input kustom.",
        path: "Insert-Sorting/",
        tag: "Interaktif — Input bebas",
    },
    Topic {
        category: "Algoritma / Sorting",
        title: "Bubble Sort",
        desc: "Visualisasi animasi proses pengurutan data dengan prinsip bubble sort, dilengkapi simulasi input kustom.",
        path: "Bubble-Sorting/",
        tag: "Interaktif — Input bebas",
    },
];

pub fn topic_cards(limit: Option<usize>) -> String {
    let base = base_path();
    TOPICS
        .iter()
        .take(limit.unwrap_or(usize::MAX))
        .map(|t| {
            format!(
                r##"<a class="topic-card glass" href="{base}{path}">
  <span class="label">{cat}</span>
  <h3>{title}</h3>
  <p>{desc}</p>
  <div class="topic-meta">{tag}</div>
</a>"##,
                base = base,
                path = t.path,
                cat = t.category,
                title = t.title,
                desc = t.desc,
                tag = t.tag
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub async fn handler() -> Html<String> {
    let body = format!(
        r##"
<style>
  .page {{ max-width: 980px; margin: 0 auto; padding: 16px 24px 0; }}
  .page h1 {{ font-size: clamp(1.8rem, 4vw, 2.6rem); margin: 14px 0 10px; }}
  .page > p {{ max-width: 560px; margin-bottom: 28px; line-height: 1.75; }}
</style>
<main class="page">
  <span class="label">MyLearn</span>
  <h1>Semua Pembelajaran</h1>
  <p>Kumpulan topik yang sedang dan sudah saya pelajari. Pilih salah satu untuk membuka simulasinya.</p>
  <div class="topic-grid">{cards}</div>
</main>
"##,
        cards = topic_cards(None)
    );
    Html(layout("MyLearn", "mylearn", &body))
}
