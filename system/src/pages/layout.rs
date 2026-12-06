// Layout bersama untuk semua halaman.
// CSS & JS disimpan sebagai konstanta biasa (tanpa escape {{ }}), placeholder
// diganti dengan .replace().

use crate::base_path;
/// Tahun sekarang (zona waktu UTC_OFFSET_HOURS).
fn current_year() -> i64 {
    crate::content::today().0
}

pub const CSS: &str = r##"
/* ===== TOKENS — LIQUID GLASS ===== */
:root {
  --radius-sm: 8px; --radius-md: 14px; --radius-lg: 22px; --radius-xl: 32px;
  --transition: 240ms cubic-bezier(0.4, 0, 0.2, 1);
}
[data-theme="dark"] {
  --bg-base: #0a0a0f; --bg-layer: #101018; --bg-elevated: #16161f;
  --glass-bg: rgba(255,255,255,0.045); --glass-border: rgba(255,255,255,0.09);
  --glass-hover: rgba(255,255,255,0.08); --glass-active: rgba(255,255,255,0.12);
  --glass-blur: blur(28px) saturate(1.6);
  --text-primary: #f0f0f4; --text-secondary: #9898b0; --text-muted: #6a6a82;
  --accent: #6c8eff; --accent-soft: rgba(108,142,255,0.14); --accent-border: rgba(108,142,255,0.28);
  --success: #4ade80; --warning: #fbbf24; --danger: #f87171;
  --shadow-md: 0 4px 24px rgba(0,0,0,0.6); --glow: 0 0 40px rgba(108,142,255,0.08);
  --orb-a: rgba(108,142,255,0.20); --orb-b: rgba(168,108,255,0.14);
}
[data-theme="light"] {
  --bg-base: #f2f2f7; --bg-layer: #ffffff; --bg-elevated: #f9f9fc;
  --glass-bg: rgba(255,255,255,0.65); --glass-border: rgba(0,0,0,0.08);
  --glass-hover: rgba(255,255,255,0.80); --glass-active: rgba(255,255,255,0.90);
  --glass-blur: blur(28px) saturate(1.8);
  --text-primary: #1a1a2e; --text-secondary: #5a5a72; --text-muted: #77778f;
  --accent: #3a6bdf; --accent-soft: rgba(58,107,223,0.10); --accent-border: rgba(58,107,223,0.22);
  --success: #16a34a; --warning: #d97706; --danger: #dc2626;
  --shadow-md: 0 4px 24px rgba(0,0,0,0.10); --glow: 0 0 40px rgba(58,107,223,0.06);
  --orb-a: rgba(58,107,223,0.16); --orb-b: rgba(168,108,255,0.12);
}

/* ===== RESET & BASE ===== */
*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }
html { scroll-behavior: smooth; }
body {
  font-family: 'Inter', system-ui, -apple-system, sans-serif;
  background: var(--bg-base); color: var(--text-primary);
  min-height: 100vh; line-height: 1.6; font-size: 15px;
  -webkit-font-smoothing: antialiased;
  transition: background var(--transition), color var(--transition);
}
/* Orb berwarna di belakang kaca supaya efek blur terlihat */
body::before {
  content: ""; position: fixed; inset: 0; z-index: -1; pointer-events: none;
  background:
    radial-gradient(600px 400px at 15% 10%, var(--orb-a), transparent 70%),
    radial-gradient(500px 400px at 85% 30%, var(--orb-b), transparent 70%);
}
a { color: var(--accent); }
h1, h2, h3 { letter-spacing: -0.02em; line-height: 1.2; }
p { color: var(--text-secondary); }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }

/* ===== NAVBAR ===== */
.navbar {
  position: fixed; top: 16px; left: 50%; transform: translateX(-50%);
  width: calc(100% - 48px); max-width: 980px; height: 56px; z-index: 1000;
  display: flex; align-items: center; justify-content: space-between; padding: 0 20px;
  background: var(--glass-bg); border: 1px solid var(--glass-border);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border-radius: var(--radius-xl); box-shadow: var(--shadow-md), var(--glow);
}
.navbar-brand { font-weight: 700; font-size: 15px; color: var(--text-primary); text-decoration: none; }
.navbar-brand span { color: var(--accent); }
.navbar-nav { display: flex; gap: 4px; list-style: none; }
.navbar-nav a {
  display: block; padding: 6px 14px; border-radius: var(--radius-md);
  color: var(--text-secondary); text-decoration: none; font-size: 13.5px; font-weight: 500;
  transition: background var(--transition), color var(--transition);
}
.navbar-nav a:hover { background: var(--glass-hover); color: var(--text-primary); }
.navbar-nav a.active { background: var(--accent-soft); color: var(--accent); }
.btn-theme {
  display: flex; align-items: center; gap: 6px; padding: 6px 12px; cursor: pointer;
  border-radius: var(--radius-md); border: 1px solid var(--glass-border);
  background: var(--glass-bg); color: var(--text-secondary); font: inherit; font-size: 12.5px;
  transition: background var(--transition);
}
.btn-theme:hover { background: var(--glass-hover); }
.btn-theme svg { width: 15px; height: 15px; }

/* ===== LAYOUT UTILITAS ===== */
.page-wrapper { padding-top: 96px; }
.container { max-width: 980px; margin: 0 auto; padding: 0 24px; }
.glass {
  background: var(--glass-bg); border: 1px solid var(--glass-border);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border-radius: var(--radius-lg); box-shadow: var(--shadow-md);
  transition: background var(--transition), border-color var(--transition);
}
.glass:hover { background: var(--glass-hover); }
.label {
  display: inline-block; padding: 4px 12px; border-radius: 999px; font-size: 12px; font-weight: 500;
  background: var(--accent-soft); color: var(--accent); border: 1px solid var(--accent-border);
}
.section { padding: 40px 0; }
.section-head { display: flex; justify-content: space-between; align-items: baseline; margin-bottom: 20px; }
footer { padding: 48px 0 32px; text-align: center; color: var(--text-muted); font-size: 13px; }

/* ===== TOMBOL ===== */
.btn-primary {
  display: inline-block; padding: 11px 24px; border-radius: var(--radius-md); border: none;
  background: var(--accent); color: #fff; font: inherit; font-size: 13.5px; font-weight: 600;
  text-decoration: none; cursor: pointer; transition: opacity var(--transition), transform var(--transition);
}
.btn-primary:hover { opacity: .88; transform: translateY(-1px); }
.btn-primary:disabled { opacity: .45; cursor: not-allowed; transform: none; }
.btn-ghost {
  display: inline-block; padding: 11px 20px; border-radius: var(--radius-md); cursor: pointer;
  border: 1px solid var(--glass-border); background: var(--glass-bg); color: var(--text-secondary);
  font: inherit; font-size: 13.5px; font-weight: 500; text-decoration: none;
}
.btn-ghost:hover { background: var(--glass-hover); color: var(--text-primary); }

/* ===== KARTU TOPIK ===== */
.topic-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 16px; }
.topic-card { display: block; padding: 22px; text-decoration: none; color: inherit; }
.topic-card h3 { font-size: 17px; margin: 10px 0 6px; color: var(--text-primary); }
.topic-card p { font-size: 13.5px; line-height: 1.6; }
.topic-meta { margin-top: 14px; font-size: 12px; color: var(--accent); }

/* ===== LOADER ===== */
.loader-overlay {
  position: fixed; inset: 0; z-index: 9999; display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 28px; background: var(--bg-base);
  transition: opacity .5s ease, visibility .5s ease;
}
.loader-hidden { opacity: 0; visibility: hidden; }
.book {
  position: relative; width: 74px; height: 92px; border-radius: 6px 12px 12px 6px;
  background: linear-gradient(135deg, var(--accent), #a86cff);
  box-shadow: inset 8px 0 0 rgba(0,0,0,.22), 0 10px 30px rgba(108,142,255,.35);
  animation: hop 1.1s ease-in-out infinite;
}
.book::after { /* halaman */
  content: ""; position: absolute; right: -5px; top: 5px; bottom: 5px; width: 6px;
  background: repeating-linear-gradient(#fff 0 2px, #d8d8e8 2px 3px); border-radius: 0 3px 3px 0;
}
.book-face { position: absolute; left: 50%; top: 34px; transform: translateX(-50%); width: 40px; }
.eyes { display: flex; justify-content: space-between; }
.eye { width: 8px; height: 8px; border-radius: 50%; background: #fff; animation: blink 3s infinite; }
.smile { width: 16px; height: 8px; margin: 8px auto 0; border-bottom: 3px solid #fff; border-radius: 0 0 16px 16px; }
.grad-cap { position: absolute; top: -14px; left: -8px; width: 90px; height: 14px; background: #1d1d2b; transform: skewX(-18deg); border-radius: 2px; }
.grad-cap::after { content: ""; position: absolute; right: 10px; top: 4px; width: 3px; height: 18px; background: var(--warning); }
.loader-text { font-weight: 600; letter-spacing: -.01em; color: var(--text-secondary); animation: pulse 2s ease-in-out infinite; }
@keyframes hop { 0%,100% { transform: translateY(0); } 50% { transform: translateY(-14px); } }
@keyframes blink { 0%,94%,100% { transform: scaleY(1); } 97% { transform: scaleY(.1); } }
@keyframes pulse { 0%,100% { opacity: 1; } 50% { opacity: .5; } }
@media (prefers-reduced-motion: reduce) { .book, .eye, .loader-text { animation: none; } html { scroll-behavior: auto; } }

@media (max-width: 640px) {
  .navbar { width: calc(100% - 24px); padding: 0 12px; }
  .navbar-nav a { padding: 6px 9px; font-size: 12.5px; }
  .btn-theme span { display: none; }
}
"##;

pub const SCRIPT: &str = r##"
function applyTheme(t) {
  document.documentElement.setAttribute('data-theme', t);
  try { localStorage.setItem('theme', t); } catch (e) {}
  var dark = t === 'dark';
  document.getElementById('iconSun').style.display  = dark ? 'block' : 'none';
  document.getElementById('iconMoon').style.display = dark ? 'none' : 'block';
  document.getElementById('themeLabel').textContent = dark ? 'Light' : 'Dark';
}
function toggleTheme() {
  applyTheme(document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark');
}
applyTheme(document.documentElement.getAttribute('data-theme'));

// Loader: tampil di setiap load halaman. Ubah 2000 (ms) sesuai selera.
setTimeout(function () {
  document.getElementById('loaderOverlay').classList.add('loader-hidden');
}, 2000);
"##;

const SHELL: &str = r##"<!DOCTYPE html>
<html lang="id" data-theme="dark">
<head>
<meta charset="UTF-8"/>
<meta name="viewport" content="width=device-width, initial-scale=1.0"/>
<title>__TITLE__ — Learning Notes</title>
__HEAD_EXTRA__
<link rel="preconnect" href="https://fonts.googleapis.com"/>
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin/>
<link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700&display=swap" rel="stylesheet"/>
<script>
  /* set tema sebelum render agar tidak berkedip */
  try { document.documentElement.setAttribute('data-theme', localStorage.getItem('theme') || 'dark'); } catch (e) {}
</script>
<style>__CSS__</style>
</head>
<body>

<div class="loader-overlay" id="loaderOverlay">
  <div class="book">
    <div class="grad-cap"></div>
    <div class="book-face"><div class="eyes"><div class="eye"></div><div class="eye"></div></div><div class="smile"></div></div>
  </div>
  <div class="loader-text">Selamat Belajar</div>
</div>

<nav class="navbar" aria-label="Navigasi utama">
  <a class="navbar-brand" href="__BASE__">Learning<span>.</span></a>
  <ul class="navbar-nav">
    <li><a href="__BASE__" class="__NAV_HOME__">Beranda</a></li>
    <li><a href="__BASE__blog/" class="__NAV_BLOG__">Catatan</a></li>
    <li><a href="__BASE__about/" class="__NAV_ABOUT__">About</a></li>
    <li><a href="__BASE__mylearn/" class="__NAV_MYLEARN__">MyLearn</a></li>
    <li><a href="__BASE__tulis/" class="__NAV_WRITE__">Tulis</a></li>
  </ul>
  <button class="btn-theme" onclick="toggleTheme()" aria-label="Ganti tema">
    <svg id="iconSun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="5"/><path d="M12 1v2M12 21v2M4.2 4.2l1.4 1.4M18.4 18.4l1.4 1.4M1 12h2M21 12h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4"/></svg>
    <svg id="iconMoon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="display:none"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>
    <span id="themeLabel">Light</span>
  </button>
</nav>

<div class="page-wrapper">
__BODY__
  <footer><div class="container">Learning Notes __AUTHOR__ &mdash; __YEAR__</div></footer>
</div>

<script>__SCRIPT__</script>
</body>
</html>"##;

/// Nama yang tampil di footer — ganti dengan namamu.
pub const AUTHOR: &str = "Nama Kamu";

/// `active`: "home" | "blog" | "mylearn" | "about" | "admin" | "write"
pub fn layout(title: &str, active: &str, body: &str) -> String {
    let cls = |name: &str| if active == name { "active" } else { "" };
    SHELL
        .replace("__CSS__", CSS)
        .replace("__SCRIPT__", SCRIPT)
        .replace("__HEAD_EXTRA__", if active == "admin" { r#"<meta name="robots" content="noindex,nofollow"/>"# } else { "" })
        .replace("__TITLE__", title)
        .replace("__NAV_HOME__", cls("home"))
        .replace("__NAV_BLOG__", cls("blog"))
        .replace("__NAV_ABOUT__", cls("about"))
        .replace("__NAV_MYLEARN__", cls("mylearn"))
        .replace("__NAV_WRITE__", cls("write"))
        .replace("__AUTHOR__", AUTHOR)
        .replace("__YEAR__", &current_year().to_string())
        .replace("__BASE__", &base_path())
        .replace("__BODY__", body) // body terakhir agar placeholder di dalamnya tidak ikut diganti
}
