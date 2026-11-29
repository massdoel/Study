use super::layout::layout;
use axum::response::Html;

pub async fn handler() -> Html<String> {
    let body = r##"
<style>
  .page { max-width: 980px; margin: 0 auto; padding: 16px 24px 0; }
  .page h1 { font-size: clamp(1.8rem, 4vw, 2.6rem); margin: 14px 0 20px; }
  .about-card { padding: 28px; margin-bottom: 18px; }
  .about-card h3 { margin-bottom: 8px; }
  .about-card p { line-height: 1.8; }
  .stack { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
</style>
<main class="page">
  <span class="label">About</span>
  <h1>Tentang Situs Ini</h1>

    <div class="about-card glass">
    <h3>Siapa saya</h3>
    <p>Halo, saya <strong>Abdullah Jiddan AK</strong>, Mahasiswa Universitas Pamulang Prodi Sistem Informasi
       yang sedang belajar dan terus berkembang.</p>
    <p>Saya menulis di sini karena menjelaskan sesuatu dengan kata-kata sendiri adalah cara terbaik
       untuk tahu apakah saya benar-benar paham. Isinya catatan, kode, dan beberapa simulasi interaktif.</p>
    <p>Tulisan di sini masih terus berkembang dan bisa saja ada yang keliru. Kalau kamu menemukan
       kesalahan atau punya saran, saya senang mendengarnya di
       <a href="mailto:jiddanmahasiswa@gmail.com">jiddanmahasiswa@gmail.com</a>.</p>
  </div>

  <div class="about-card glass">
    <h3>Dibangun dengan</h3>
    <p>Situs catatan yang dihasilkan oleh program Rust. Tanpa framework frontend, tanpa bundler.</p>
    <div class="stack">
      <span class="label">Rust</span><span class="label">Axum</span><span class="label">Tokio</span>
      <span class="label">CSS murni</span><span class="label">JavaScript vanilla</span>
    </div>
  </div>
</main>
"##;
    Html(layout("About", "about", body))
}
