use super::{blog::post_card, layout::layout, mylearn::topic_cards};
use crate::base_path;
use crate::content;
use axum::response::Html;

pub async fn handler() -> Html<String> {
    let posts = content::load_default();
    let latest: String = posts
        .iter()
        .take(3)
        .map(post_card)
        .collect::<Vec<_>>()
        .join("\n");
    let latest_section = if latest.is_empty() {
        String::new()
    } else {
        format!(
            r##"<section class="section">
  <div class="container">
    <div class="section-head"><h2>Catatan Terbaru</h2><a href="{}blog/">Semua catatan</a></div>
    <div class="topic-grid">{}</div>
  </div>
</section>"##,
            base_path(),
            latest
        )
    };
    let body = format!(
        r##"
<style>
  .hero {{ max-width: 980px; margin: 0 auto; padding: 16px 24px 0; }}
  .hero-title {{ font-size: clamp(2rem, 5vw, 3.2rem); margin: 22px 0 18px; }}
  .hero-title span {{ color: var(--accent); }}
  .hero-desc {{ font-size: 1.05rem; max-width: 540px; line-height: 1.75; margin-bottom: 26px; }}
</style>
<section class="hero">
  <span class="label">Selamat Belajar</span>
  <h1 class="hero-title">Dokumentasi Proses <span>Pembelajaran</span> Saya</h1>
  <p class="hero-desc">Ruang dokumentasi perjalanan belajar — algoritma, struktur data, dan konsep pemrograman
     yang saya pelajari, lengkap dengan simulasi interaktif.</p>
  <a class="btn-primary" href="{base}blog/">Baca Catatan</a>
  <a class="btn-ghost" href="{base}mylearn/">Simulasi Interaktif</a>
</section>

{latest}

<section class="section">
  <div class="container">
    <div class="section-head">
      <h2>Simulasi Interaktif</h2>
      <a href="{base}mylearn/">Lihat Semua</a>
    </div>
    <div class="topic-grid">{cards}</div>
  </div>
</section>
"##,
        base = base_path(),
        latest = latest_section,
        cards = topic_cards(Some(6))
    );
    Html(layout("Beranda", "home", &body))
}
