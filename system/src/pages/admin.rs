//! Halaman /admin/ — editor tulisan di browser.
//!
//! Situs ini statis (GitHub Pages), jadi tidak ada server untuk menyimpan tulisan.
//! Editor ini memakai GitHub API: tulisan (.md) dan gambar dikirim sebagai SATU commit ke repo,
//! lalu GitHub Actions membangun ulang situs. Semua berjalan di browser; token tidak pernah
//! dikirim ke mana pun selain api.github.com. Halaman ini sengaja TIDAK memuat skrip pihak ketiga.

use super::layout::layout;
use axum::response::Html;

const CSS: &str = r##"
[hidden] { display: none !important; }
.admin { max-width: 1100px; margin: 0 auto; padding: 16px 24px 0; }
.admin h1 { font-size: clamp(1.7rem, 4vw, 2.4rem); margin: 14px 0 16px; }
.pad { padding: 22px; margin-bottom: 18px; }
.pad h3 { margin-bottom: 8px; }
.pad p, .pad li { font-size: 13.5px; line-height: 1.7; }
.pad ol { padding-left: 1.2em; margin: 8px 0 14px; color: var(--text-secondary); }
.row { display: flex; gap: 12px; flex-wrap: wrap; margin-bottom: 12px; }
.fld { display: flex; flex-direction: column; gap: 5px; flex: 1 1 180px; min-width: 0; }
.fld label, .chk { font-size: 12.5px; color: var(--text-secondary); }
.fld input, .fld textarea, .fld select {
  padding: 10px 13px; border-radius: var(--radius-md); font: inherit; font-size: 14px; width: 100%;
  background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--glass-border);
}
.chk { display: flex; align-items: center; gap: 8px; cursor: pointer; }
.msg { margin-top: 12px; padding: 11px 14px; border-radius: var(--radius-md); font-size: 13.5px; line-height: 1.6; }
.msg.ok  { background: rgba(74,222,128,.12); border: 1px solid rgba(74,222,128,.35); color: var(--text-primary); }
.msg.err { background: rgba(248,113,113,.12); border: 1px solid rgba(248,113,113,.35); color: var(--text-primary); }
.msg.info{ background: var(--accent-soft); border: 1px solid var(--accent-border); color: var(--text-primary); }
.statusbar { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; padding: 12px 18px; margin-bottom: 16px; font-size: 13.5px; }
.ws { display: grid; grid-template-columns: 250px minmax(0, 1fr); gap: 16px; align-items: start; }
.side { padding: 16px; position: sticky; top: 88px; }
.side .btn-primary { width: 100%; margin-bottom: 12px; text-align: center; }
.plist { display: flex; flex-direction: column; gap: 4px; max-height: 60vh; overflow-y: auto; }
.pitem { text-align: left; padding: 9px 11px; border-radius: var(--radius-md); border: 1px solid transparent; background: none; color: var(--text-primary); font: inherit; font-size: 13px; cursor: pointer; }
.pitem:hover { background: var(--glass-hover); }
.pitem.on { background: var(--accent-soft); border-color: var(--accent-border); }
.pitem small { display: block; color: var(--text-muted); font-size: 11.5px; }
.editor { padding: 20px; }
.toolbar { display: flex; gap: 6px; flex-wrap: wrap; margin: 4px 0 8px; }
.toolbar button, .tab {
  padding: 5px 11px; border-radius: 9px; cursor: pointer; font: inherit; font-size: 12.5px;
  background: var(--glass-bg); color: var(--text-secondary); border: 1px solid var(--glass-border);
}
.toolbar button:hover, .tab:hover { background: var(--glass-hover); color: var(--text-primary); }
.tab.on { background: var(--accent-soft); color: var(--accent); border-color: var(--accent-border); }
.tabs { display: flex; gap: 6px; margin-bottom: 8px; }
#body { min-height: 380px; resize: vertical; line-height: 1.7; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 13.5px; }
#body.drag { outline: 2px dashed var(--accent); }
.actions { display: flex; gap: 10px; flex-wrap: wrap; margin-top: 16px; align-items: center; }
.btn-danger { padding: 11px 18px; border-radius: var(--radius-md); cursor: pointer; font: inherit; font-size: 13.5px; border: 1px solid rgba(248,113,113,.4); background: rgba(248,113,113,.1); color: var(--danger); }
.hint { font-size: 12px; color: var(--text-muted); margin-top: 6px; }
.preview { min-height: 380px; padding: 18px; border-radius: var(--radius-md); border: 1px solid var(--glass-border); background: var(--bg-elevated); line-height: 1.8; overflow-wrap: anywhere; }
.preview h1,.preview h2,.preview h3 { margin: 1.1em 0 .4em; }
.preview p { color: var(--text-primary); margin: 0 0 1em; }
.preview pre { padding: 12px 14px; overflow-x: auto; border-radius: 10px; background: var(--bg-base); border: 1px solid var(--glass-border); margin-bottom: 1em; }
.preview code { font-family: ui-monospace, Menlo, monospace; font-size: .9em; }
.preview blockquote { border-left: 3px solid var(--accent); padding: 2px 14px; margin: 0 0 1em; color: var(--text-secondary); }
.preview img { max-width: 100%; border-radius: 10px; }
.preview table { border-collapse: collapse; margin-bottom: 1em; }
.preview th, .preview td { border-bottom: 1px solid var(--glass-border); padding: 6px 10px; text-align: left; }
.preview ul, .preview ol { padding-left: 1.4em; margin-bottom: 1em; }
@media (max-width: 860px) { .ws { grid-template-columns: 1fr; } .side { position: static; } .plist { max-height: 220px; } }
"##;

const HTML: &str = r##"
<main class="admin">
  <span class="label">Admin</span>
  <h1>Tulis Catatan</h1>

  <section class="pad glass" id="connectCard">
    <h3>Hubungkan ke GitHub</h3>
    <p>Editor ini menyimpan tulisan langsung ke repo-mu. Buat dulu <em>token</em> khusus untuk repo ini:</p>
    <ol>
      <li>Buka <a href="https://github.com/settings/personal-access-tokens/new" target="_blank" rel="noopener">GitHub → Fine-grained token</a>.</li>
      <li><strong>Repository access</strong>: pilih <em>Only select repositories</em>, lalu pilih repo situs ini.</li>
      <li><strong>Permissions → Repository → Contents</strong>: <em>Read and write</em>.</li>
      <li>Atur masa berlaku (misalnya 90 hari), klik <em>Generate token</em>, lalu salin dan tempel di bawah.</li>
    </ol>
    <div class="row">
      <div class="fld"><label for="cOwner">Pemilik (username)</label><input id="cOwner" autocomplete="off"/></div>
      <div class="fld"><label for="cRepo">Nama repo</label><input id="cRepo" autocomplete="off"/></div>
      <div class="fld"><label for="cBranch">Branch</label><input id="cBranch" value="main" autocomplete="off"/></div>
    </div>
    <div class="row"><div class="fld"><label for="cToken">Token</label><input id="cToken" type="password" autocomplete="off" placeholder="github_pat_..."/></div></div>
    <label class="chk"><input type="checkbox" id="cRemember"/> Ingat token di perangkat ini (jangan dicentang di komputer umum)</label>
    <div class="actions"><button class="btn-primary" id="btnConnect">Hubungkan</button></div>
    <div id="connectMsg"></div>
  </section>

  <section id="workspace" hidden>
    <div class="statusbar glass">
      <span id="statusText"></span>
      <button class="btn-ghost" id="btnDisconnect">Putuskan</button>
    </div>
    <div class="ws">
      <aside class="side glass">
        <button class="btn-primary" id="btnNew">+ Tulisan baru</button>
        <div class="plist" id="plist"></div>
      </aside>
      <div class="editor glass">
        <div class="row">
          <div class="fld" style="flex-basis:300px"><label for="fTitle">Judul</label><input id="fTitle" autocomplete="off"/></div>
          <div class="fld"><label for="fDate">Tanggal</label><input id="fDate" type="date"/></div>
        </div>
        <div class="row">
          <div class="fld"><label for="fTags">Tag (pisahkan dengan koma)</label><input id="fTags" placeholder="algoritma, rust" autocomplete="off"/></div>
          <div class="fld"><label for="fSlug">Alamat (slug)</label><input id="fSlug" autocomplete="off"/></div>
        </div>
        <div class="row"><div class="fld"><label for="fSummary">Ringkasan (opsional)</label><input id="fSummary" autocomplete="off"/></div></div>

        <div class="tabs">
          <button class="tab on" id="tabWrite" type="button">Tulis</button>
          <button class="tab" id="tabPreview" type="button">Pratinjau</button>
        </div>
        <div id="paneWrite">
          <div class="toolbar" id="toolbar">
            <button type="button" data-act="h2">H2</button>
            <button type="button" data-act="h3">H3</button>
            <button type="button" data-act="bold"><strong>B</strong></button>
            <button type="button" data-act="italic"><em>I</em></button>
            <button type="button" data-act="code">&lt;/&gt;</button>
            <button type="button" data-act="codeblock">Blok kode</button>
            <button type="button" data-act="link">Tautan</button>
            <button type="button" data-act="ul">Daftar</button>
            <button type="button" data-act="quote">Kutipan</button>
            <button type="button" data-act="table">Tabel</button>
            <button type="button" data-act="image" id="btnImage">🖼 Gambar</button>
          </div>
          <div class="fld"><textarea id="body" spellcheck="false" placeholder="Tulis dengan Markdown. Tempel (Ctrl+V) atau seret gambar ke sini."></textarea></div>
          <input type="file" id="fileInput" accept="image/*" multiple hidden/>
          <div class="hint">Gambar otomatis diperkecil (maks. 1600 px) sebelum diunggah.</div>
        </div>
        <div id="panePreview" hidden>
          <div class="preview" id="preview"></div>
          <div class="hint">Pratinjau sederhana. Tabel, kode, gambar, dan daftar tampil; HTML mentah dan catatan kaki baru terlihat di situs.</div>
        </div>

        <div class="actions">
          <label class="chk"><input type="checkbox" id="fDraft" checked/> Draf (jangan tampilkan di situs)</label>
        </div>
        <div class="actions">
          <button class="btn-primary" id="btnSave">Simpan ke GitHub</button>
          <button class="btn-danger" id="btnDelete" hidden>Hapus tulisan</button>
        </div>
        <div id="saveMsg"></div>
      </div>
    </div>
  </section>
</main>
"##;

const JS: &str = r##"
(function () {
'use strict';
var $ = function (id) { return document.getElementById(id); };
var API = 'https://api.github.com';
var cfg = { owner: '', repo: '', branch: 'main', token: '' };
var images = {};          // nama file -> { b64, url, uploaded }
var remoteAssets = {};    // nama file yang sudah ada di repo
var posts = [];
var cur = { origSlug: null, extra: {} };
var dirty = false, slugTouched = false, busy = false;
var DRAFT_KEY = 'ln_admin_draft';

/* ---------- util ---------- */
function setMsg(id, kind, text, linkHref, linkText) {
  var el = $(id); el.innerHTML = '';
  if (!text) return;
  var d = document.createElement('div'); d.className = 'msg ' + kind; d.textContent = text;
  if (linkHref) { d.appendChild(document.createTextNode(' ')); var a = document.createElement('a'); a.href = linkHref; a.target = '_blank'; a.rel = 'noopener'; a.textContent = linkText; d.appendChild(a); }
  el.appendChild(d);
}
function slugify(s) {
  return String(s).toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '-').replace(/^-+|-+$/g, '');
}
function b64utf8(str) {
  var bytes = new TextEncoder().encode(str), bin = '';
  for (var i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
  return btoa(bin);
}
function todayStr() {
  var d = new Date(), p = function (n) { return (n < 10 ? '0' : '') + n; };
  return d.getFullYear() + '-' + p(d.getMonth() + 1) + '-' + p(d.getDate());
}
function siteBase() { return location.pathname.replace(/admin\/?(index\.html)?$/, ''); }

/* ---------- GitHub API ---------- */
async function gh(path, method, body, accept) {
  var res = await fetch(API + path, {
    method: method || 'GET',
    headers: {
      'Authorization': 'Bearer ' + cfg.token,
      'Accept': accept || 'application/vnd.github+json',
      'X-GitHub-Api-Version': '2022-11-28',
      'Content-Type': 'application/json'
    },
    body: body ? JSON.stringify(body) : undefined
  });
  if (!res.ok) {
    var detail = ''; try { detail = (await res.json()).message || ''; } catch (e) {}
    var hint = res.status === 401 ? 'Token salah atau sudah kedaluwarsa.'
      : (res.status === 403 || res.status === 404) ? 'Token tidak punya izin "Contents: Read and write" untuk repo ini, atau nama repo/branch salah.'
      : res.status === 422 ? 'Branch berubah saat menyimpan. Coba simpan lagi.' : '';
    var err = new Error('GitHub ' + res.status + (detail ? ' — ' + detail : '') + (hint ? '. ' + hint : ''));
    err.status = res.status; throw err;
  }
  if (accept && accept.indexOf('raw') > -1) return res.text();
  return res.status === 204 ? null : res.json();
}
function rp() { return '/repos/' + encodeURIComponent(cfg.owner) + '/' + encodeURIComponent(cfg.repo); }

/* ---------- koneksi ---------- */
function detectRepo() {
  var host = location.hostname, seg = location.pathname.split('/').filter(Boolean);
  if (/\.github\.io$/.test(host)) {
    $('cOwner').value = host.replace(/\.github\.io$/, '');
    $('cRepo').value = (seg[0] && seg[0] !== 'admin') ? seg[0] : host;
  }
}
function loadSaved() {
  try {
    var s = JSON.parse(localStorage.getItem('ln_cfg') || 'null');
    if (s) { $('cOwner').value = s.owner || ''; $('cRepo').value = s.repo || ''; $('cBranch').value = s.branch || 'main'; }
    var t = sessionStorage.getItem('ln_token') || localStorage.getItem('ln_token');
    if (t) { $('cToken').value = t; if (localStorage.getItem('ln_token')) $('cRemember').checked = true; }
  } catch (e) {}
}
async function connect() {
  cfg.owner = $('cOwner').value.trim(); cfg.repo = $('cRepo').value.trim();
  cfg.branch = $('cBranch').value.trim() || 'main'; cfg.token = $('cToken').value.trim();
  if (!cfg.owner || !cfg.repo || !cfg.token) { setMsg('connectMsg', 'err', 'Lengkapi pemilik, nama repo, dan token.'); return; }
  setMsg('connectMsg', 'info', 'Menghubungkan…');
  try {
    var r = await gh(rp());
    if (r.permissions && r.permissions.push === false) throw new Error('Token hanya bisa membaca repo ini. Beri izin Contents: Read and write.');
    await gh(rp() + '/git/ref/heads/' + encodeURI(cfg.branch));
    try {
      localStorage.setItem('ln_cfg', JSON.stringify({ owner: cfg.owner, repo: cfg.repo, branch: cfg.branch }));
      sessionStorage.removeItem('ln_token'); localStorage.removeItem('ln_token');
      (($('cRemember').checked) ? localStorage : sessionStorage).setItem('ln_token', cfg.token);
    } catch (e) {}
    $('connectCard').hidden = true; $('workspace').hidden = false;
    $('statusText').textContent = 'Terhubung ke ' + cfg.owner + '/' + cfg.repo + ' (branch ' + cfg.branch + ')';
    setMsg('connectMsg', '', '');
    await loadPosts();
    restoreDraft();
  } catch (e) { setMsg('connectMsg', 'err', e.message); }
}
function disconnect() {
  cfg.token = '';
  try { sessionStorage.removeItem('ln_token'); localStorage.removeItem('ln_token'); } catch (e) {}
  $('cToken').value = ''; $('workspace').hidden = true; $('connectCard').hidden = false;
}

/* ---------- daftar tulisan ---------- */
function parseFM(text) {
  text = text.replace(/\r\n/g, '\n');
  var meta = {}, body = text;
  if (text.indexOf('---\n') === 0) {
    var end = text.indexOf('\n---', 4);
    if (end > -1) {
      text.slice(4, end).split('\n').forEach(function (line) {
        var i = line.indexOf(':'); if (i < 0) return;
        meta[line.slice(0, i).trim().toLowerCase()] = line.slice(i + 1).trim().replace(/^"|"$/g, '');
      });
      body = text.slice(end + 4).replace(/^\n+/, '');
    }
  }
  return { meta: meta, body: body };
}
async function loadPosts() {
  var list = $('plist'); list.textContent = 'Memuat…';
  posts = []; remoteAssets = {};
  try {
    var files = await gh(rp() + '/contents/content?ref=' + encodeURIComponent(cfg.branch));
    var mds = files.filter(function (f) { return f.type === 'file' && /\.md$/.test(f.name); }).slice(0, 80);
    var texts = await Promise.all(mds.map(function (f) {
      return gh(rp() + '/contents/' + encodeURI(f.path) + '?ref=' + encodeURIComponent(cfg.branch), 'GET', null, 'application/vnd.github.raw+json');
    }));
    posts = mds.map(function (f, i) {
      var p = parseFM(texts[i]);
      return { slug: f.name.replace(/\.md$/, ''), meta: p.meta, body: p.body };
    });
  } catch (e) { if (e.status !== 404) setMsg('saveMsg', 'err', 'Gagal memuat daftar tulisan: ' + e.message); }
  try {
    var as = await gh(rp() + '/contents/content/assets?ref=' + encodeURIComponent(cfg.branch));
    as.forEach(function (a) { remoteAssets[a.name] = 1; });
  } catch (e) {}
  posts.sort(function (a, b) { return (b.meta.date || '').localeCompare(a.meta.date || ''); });
  renderList();
}
function renderList() {
  var list = $('plist'); list.innerHTML = '';
  if (!posts.length) { list.textContent = 'Belum ada tulisan.'; return; }
  posts.forEach(function (p) {
    var b = document.createElement('button'); b.type = 'button';
    b.className = 'pitem' + (cur.origSlug === p.slug ? ' on' : '');
    b.textContent = p.meta.title || p.slug;
    var s = document.createElement('small');
    s.textContent = (p.meta.date || '') + (p.meta.draft === 'true' ? ' · draf' : '');
    b.appendChild(s); b.onclick = function () { openPost(p); }; list.appendChild(b);
  });
}

/* ---------- editor ---------- */
function confirmDiscard() { return !dirty || confirm('Ada perubahan yang belum disimpan. Lanjutkan dan buang perubahan?'); }
function fill(o) {
  $('fTitle').value = o.title || ''; $('fDate').value = o.date || todayStr();
  $('fTags').value = o.tags || ''; $('fSummary').value = o.summary || '';
  $('fSlug').value = o.slug || ''; $('body').value = o.body || '';
  $('fDraft').checked = o.draft !== false;
  cur.origSlug = o.origSlug || null; cur.extra = o.extra || {};
  slugTouched = !!o.origSlug; dirty = false;
  $('btnDelete').hidden = !cur.origSlug;
  setMsg('saveMsg', '', ''); renderList(); showTab('write');
}
function newPost() { if (!confirmDiscard()) return; try { localStorage.removeItem(DRAFT_KEY); } catch (e) {} fill({}); }
function openPost(p) {
  if (!confirmDiscard()) return;
  var m = p.meta, extra = {};
  Object.keys(m).forEach(function (k) { if (['title', 'date', 'tags', 'summary', 'draft'].indexOf(k) < 0) extra[k] = m[k]; });
  fill({
    title: m.title || p.slug, date: m.date, tags: (m.tags || '').replace(/^\[|\]$/g, ''),
    summary: m.summary, slug: p.slug, origSlug: p.slug, body: p.body, draft: m.draft === 'true', extra: extra
  });
}
function buildMarkdown() {
  var one = function (s) { return String(s).replace(/\s*\n\s*/g, ' ').trim(); };
  var L = ['---', 'title: ' + one($('fTitle').value), 'date: ' + $('fDate').value, 'tags: ' + one($('fTags').value)];
  if ($('fSummary').value.trim()) L.push('summary: ' + one($('fSummary').value));
  Object.keys(cur.extra).forEach(function (k) { L.push(k + ': ' + cur.extra[k]); });
  L.push('draft: ' + ($('fDraft').checked ? 'true' : 'false'), '---', '', $('body').value.replace(/\s+$/, '') + '\n');
  return L.join('\n');
}
function saveDraft() {
  try {
    localStorage.setItem(DRAFT_KEY, JSON.stringify({
      title: $('fTitle').value, date: $('fDate').value, tags: $('fTags').value, summary: $('fSummary').value,
      slug: $('fSlug').value, body: $('body').value, draft: $('fDraft').checked, origSlug: cur.origSlug, extra: cur.extra
    }));
  } catch (e) {}
}
function restoreDraft() {
  try {
    var d = JSON.parse(localStorage.getItem(DRAFT_KEY) || 'null');
    if (d && (d.title || d.body)) {
      fill(d); dirty = true;
      setMsg('saveMsg', 'info', 'Draf lokal yang belum tersimpan dipulihkan. Gambar yang belum diunggah perlu ditambahkan lagi.');
      return;
    }
  } catch (e) {}
  fill({});
}
function markDirty() { dirty = true; saveDraft(); }

/* ---------- toolbar ---------- */
function ta() { return $('body'); }
function insertAt(text) {
  var t = ta(), s = t.selectionStart; t.setRangeText(text, s, t.selectionEnd, 'end'); t.focus(); markDirty(); return s;
}
function wrap(a, b, ph) {
  var t = ta(), s = t.selectionStart, e = t.selectionEnd, sel = t.value.slice(s, e) || ph;
  t.setRangeText(a + sel + b, s, e, 'end'); t.setSelectionRange(s + a.length, s + a.length + sel.length); t.focus(); markDirty();
}
function prefix(p) {
  var t = ta(), s = t.selectionStart, ls = t.value.lastIndexOf('\n', s - 1) + 1;
  t.setRangeText(p, ls, ls, 'end'); t.focus(); markDirty();
}
var ACTS = {
  h2: function () { prefix('## '); }, h3: function () { prefix('### '); },
  bold: function () { wrap('**', '**', 'teks tebal'); }, italic: function () { wrap('*', '*', 'teks miring'); },
  code: function () { wrap('`', '`', 'kode'); },
  codeblock: function () { wrap('\n```\n', '\n```\n', 'tulis kode di sini'); },
  link: function () { wrap('[', '](https://)', 'teks tautan'); },
  ul: function () { prefix('- '); }, quote: function () { prefix('> '); },
  table: function () { insertAt('\n| Kolom A | Kolom B |\n|---------|---------|\n| isi     | isi     |\n'); },
  image: function () { $('fileInput').click(); }
};

/* ---------- gambar ---------- */
function readAsDataURL(file) {
  return new Promise(function (ok, no) { var r = new FileReader(); r.onload = function () { ok(r.result); }; r.onerror = no; r.readAsDataURL(file); });
}
async function processImage(file) {
  var type = file.type;
  if (type === 'image/gif' || type === 'image/svg+xml') {
    var d = await readAsDataURL(file);
    return { b64: d.split(',')[1], url: d, ext: type === 'image/gif' ? 'gif' : 'svg' };
  }
  var src = await readAsDataURL(file);
  var img = await new Promise(function (ok, no) { var i = new Image(); i.onload = function () { ok(i); }; i.onerror = no; i.src = src; });
  var scale = Math.min(1, 1600 / img.naturalWidth);
  var c = document.createElement('canvas');
  c.width = Math.round(img.naturalWidth * scale); c.height = Math.round(img.naturalHeight * scale);
  c.getContext('2d').drawImage(img, 0, 0, c.width, c.height);
  var png = type === 'image/png', out = c.toDataURL(png ? 'image/png' : 'image/jpeg', 0.85);
  return { b64: out.split(',')[1], url: out, ext: png ? 'png' : 'jpg' };
}
async function addImages(files) {
  for (var i = 0; i < files.length; i++) {
    var f = files[i]; if (!/^image\//.test(f.type)) continue;
    try {
      var r = await processImage(f);
      var base = slugify(f.name.replace(/\.[^.]+$/, '')) || 'gambar';
      var name = base + '-' + Date.now().toString(36) + '.' + r.ext;
      images[name] = { b64: r.b64, url: r.url, uploaded: false };
      var alt = 'deskripsi gambar', s = insertAt('\n![' + alt + '](/assets/' + name + ')\n');
      ta().setSelectionRange(s + 3, s + 3 + alt.length);
      if (r.b64.length * 0.75 > 3e6) setMsg('saveMsg', 'info', 'Gambar ' + f.name + ' cukup besar (>3 MB). Pertimbangkan memperkecilnya.');
    } catch (e) { setMsg('saveMsg', 'err', 'Gagal memproses ' + f.name + '.'); }
  }
}

/* ---------- pratinjau (renderer mini, tanpa pustaka pihak ketiga) ---------- */
function esc(s) { return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'); }
function safeUrl(u) { return /^\s*(javascript|data|vbscript):/i.test(u) ? '#' : u.replace(/"/g, '%22'); }
function resolveImg(u) {
  var m = u.match(/^\/assets\/(.+)$/);
  if (m) {
    var name; try { name = decodeURIComponent(m[1]); } catch (e) { name = m[1]; }
    if (images[name]) return images[name].url;
    if (cfg.owner) return 'https://raw.githubusercontent.com/' + cfg.owner + '/' + cfg.repo + '/' + cfg.branch + '/content/assets/' + m[1];
  }
  return safeUrl(u);
}
function inline(s) {
  s = esc(s);
  s = s.replace(/`([^`]+)`/g, '<code>$1</code>');
  s = s.replace(/!\[([^\]]*)\]\(([^)\s]+)\)/g, function (m, a, u) { return '<img alt="' + a.replace(/"/g, '&quot;') + '" src="' + resolveImg(u) + '">'; });
  s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, function (m, t, u) { return '<a href="' + safeUrl(u) + '" target="_blank" rel="noopener">' + t + '</a>'; });
  s = s.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>').replace(/\*([^*]+)\*/g, '<em>$1</em>').replace(/~~([^~]+)~~/g, '<del>$1</del>');
  return s;
}
function mdToHtml(src) {
  var lines = src.replace(/\r\n/g, '\n').split('\n'), out = [], i = 0, m;
  var LI = /^\s*([-*+]|\d+\.)\s+/;
  var isSep = function (l) { return /^\s*\|?\s*:?-{2,}:?\s*(\|\s*:?-{2,}:?\s*)*\|?\s*$/.test(l); };
  var cells = function (l) { return l.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map(function (c) { return c.trim(); }); };
  var starts = function (l) { return /^(```|#{1,6}\s|>\s?|-{3,}\s*$)/.test(l) || LI.test(l); };
  while (i < lines.length) {
    var l = lines[i];
    if (/^```/.test(l)) {
      var code = []; i++;
      while (i < lines.length && !/^```/.test(lines[i])) { code.push(lines[i]); i++; }
      i++; out.push('<pre><code>' + esc(code.join('\n')) + '</code></pre>'); continue;
    }
    if (!l.trim()) { i++; continue; }
    if ((m = l.match(/^(#{1,6})\s+(.*)$/))) { out.push('<h' + m[1].length + '>' + inline(m[2]) + '</h' + m[1].length + '>'); i++; continue; }
    if (/^(-{3,}|\*{3,})\s*$/.test(l)) { out.push('<hr>'); i++; continue; }
    if (/^>\s?/.test(l)) {
      var q = []; while (i < lines.length && /^>\s?/.test(lines[i])) { q.push(lines[i].replace(/^>\s?/, '')); i++; }
      out.push('<blockquote>' + mdToHtml(q.join('\n')) + '</blockquote>'); continue;
    }
    if (LI.test(l)) {
      var ord = /^\s*\d+\./.test(l), items = [];
      while (i < lines.length && LI.test(lines[i])) {
        var t = lines[i].replace(LI, ''), cb = t.match(/^\[( |x)\]\s+/i);
        if (cb) t = t.slice(cb[0].length);
        items.push('<li>' + (cb ? '<input type="checkbox" disabled' + (cb[1] !== ' ' ? ' checked' : '') + '> ' : '') + inline(t) + '</li>'); i++;
      }
      out.push((ord ? '<ol>' : '<ul>') + items.join('') + (ord ? '</ol>' : '</ul>')); continue;
    }
    if (l.indexOf('|') > -1 && i + 1 < lines.length && isSep(lines[i + 1])) {
      var head = cells(l), rows = []; i += 2;
      while (i < lines.length && lines[i].indexOf('|') > -1 && lines[i].trim()) { rows.push(cells(lines[i])); i++; }
      out.push('<table><thead><tr>' + head.map(function (c) { return '<th>' + inline(c) + '</th>'; }).join('') + '</tr></thead><tbody>' +
        rows.map(function (r) { return '<tr>' + r.map(function (c) { return '<td>' + inline(c) + '</td>'; }).join('') + '</tr>'; }).join('') + '</tbody></table>');
      continue;
    }
    var para = [];
    while (i < lines.length && lines[i].trim() && !(para.length && starts(lines[i]))) { para.push(lines[i]); i++; }
    out.push('<p>' + inline(para.join(' ')) + '</p>');
  }
  return out.join('\n');
}
function showTab(which) {
  var w = which === 'write';
  $('paneWrite').hidden = !w; $('panePreview').hidden = w;
  $('tabWrite').classList.toggle('on', w); $('tabPreview').classList.toggle('on', !w);
  if (!w) $('preview').innerHTML = mdToHtml($('body').value) || '<p style="color:var(--text-muted)">Belum ada isi.</p>';
}

/* ---------- simpan / hapus (satu commit) ---------- */
async function commitFiles(files, message) {
  var b = encodeURI(cfg.branch);
  var ref = await gh(rp() + '/git/ref/heads/' + b), parentSha = ref.object.sha;
  var parent = await gh(rp() + '/git/commits/' + parentSha), tree = [];
  for (var i = 0; i < files.length; i++) {
    var f = files[i];
    if (f.del) { tree.push({ path: f.path, mode: '100644', type: 'blob', sha: null }); continue; }
    var blob = await gh(rp() + '/git/blobs', 'POST', { content: f.b64, encoding: 'base64' });
    tree.push({ path: f.path, mode: '100644', type: 'blob', sha: blob.sha });
  }
  var nt = await gh(rp() + '/git/trees', 'POST', { base_tree: parent.tree.sha, tree: tree });
  var c = await gh(rp() + '/git/commits', 'POST', { message: message, tree: nt.sha, parents: [parentSha] });
  await gh(rp() + '/git/refs/heads/' + b, 'PATCH', { sha: c.sha });
}
function afterCommit(slug, verb) {
  var actions = 'https://github.com/' + cfg.owner + '/' + cfg.repo + '/actions';
  setMsg('saveMsg', 'ok', verb + ' Situs sedang dibangun ulang (sekitar 3–6 menit). Pantau di tab Actions:', actions, 'buka Actions');
}
async function save() {
  if (busy) return;
  var title = $('fTitle').value.trim(), slug = $('fSlug').value.trim() || slugify(title);
  if (!title) { setMsg('saveMsg', 'err', 'Judul wajib diisi.'); return; }
  if (!slug || slug !== slugify(slug)) { setMsg('saveMsg', 'err', 'Alamat (slug) hanya boleh huruf, angka, dan tanda hubung.'); return; }
  if (!/^\d{4}-\d{2}-\d{2}$/.test($('fDate').value)) { setMsg('saveMsg', 'err', 'Tanggal belum diisi.'); return; }
  if (slug !== cur.origSlug && posts.some(function (p) { return p.slug === slug; }) && !confirm('Sudah ada tulisan dengan alamat "' + slug + '". Timpa?')) return;

  var used = {}, missing = [];
  $('body').value.replace(/\/assets\/([^\s)"']+)/g, function (m, n) { try { n = decodeURIComponent(n); } catch (e) {} used[n] = 1; return m; });
  var files = [{ path: 'content/' + slug + '.md', b64: b64utf8(buildMarkdown()) }];
  Object.keys(used).forEach(function (n) {
    if (images[n] && !images[n].uploaded) files.push({ path: 'content/assets/' + n, b64: images[n].b64 });
    else if (!images[n] && !remoteAssets[n]) missing.push(n);
  });
  if (missing.length && !confirm('Gambar berikut belum ada di repo dan akan tampil rusak:\n' + missing.join('\n') + '\n\nTetap simpan?')) return;
  if (cur.origSlug && cur.origSlug !== slug) files.push({ path: 'content/' + cur.origSlug + '.md', del: true });

  busy = true; $('btnSave').disabled = true; setMsg('saveMsg', 'info', 'Menyimpan ke GitHub…');
  try {
    await commitFiles(files, (cur.origSlug ? 'Ubah catatan: ' : 'Catatan baru: ') + title);
    files.forEach(function (f) { var n = f.path.replace('content/assets/', ''); if (images[n]) { images[n].uploaded = true; remoteAssets[n] = 1; } });
    cur.origSlug = slug; $('fSlug').value = slug; $('btnDelete').hidden = false; dirty = false;
    try { localStorage.removeItem(DRAFT_KEY); } catch (e) {}
    await loadPosts();
    afterCommit(slug, $('fDraft').checked ? 'Tersimpan sebagai draf (tidak tampil di situs).' : 'Tersimpan.');
  } catch (e) { setMsg('saveMsg', 'err', 'Gagal menyimpan: ' + e.message); }
  busy = false; $('btnSave').disabled = false;
}
async function del() {
  if (busy || !cur.origSlug) return;
  if (!confirm('Hapus tulisan "' + cur.origSlug + '" dari repo? Ini bisa dipulihkan lewat riwayat Git, tetapi hilang dari situs.')) return;
  busy = true;
  try {
    await commitFiles([{ path: 'content/' + cur.origSlug + '.md', del: true }], 'Hapus catatan: ' + cur.origSlug);
    try { localStorage.removeItem(DRAFT_KEY); } catch (e) {}
    await loadPosts(); fill({});
    afterCommit('', 'Tulisan dihapus.');
  } catch (e) { setMsg('saveMsg', 'err', 'Gagal menghapus: ' + e.message); }
  busy = false;
}

/* ---------- pasang event ---------- */
$('btnConnect').onclick = connect; $('btnDisconnect').onclick = disconnect;
$('btnNew').onclick = newPost; $('btnSave').onclick = save; $('btnDelete').onclick = del;
$('tabWrite').onclick = function () { showTab('write'); }; $('tabPreview').onclick = function () { showTab('preview'); };
$('toolbar').addEventListener('click', function (e) { var a = e.target.closest('button'); if (a && ACTS[a.dataset.act]) ACTS[a.dataset.act](); });
$('fileInput').onchange = function () { addImages(this.files).then(function () { $('fileInput').value = ''; }); };
['fTitle', 'fDate', 'fTags', 'fSummary', 'fDraft'].forEach(function (id) { $(id).addEventListener('input', markDirty); });
$('body').addEventListener('input', markDirty);
$('fTitle').addEventListener('input', function () { if (!slugTouched) $('fSlug').value = slugify($('fTitle').value); });
$('fSlug').addEventListener('input', function () { slugTouched = true; });
$('body').addEventListener('paste', function (e) {
  var fs = e.clipboardData && e.clipboardData.files;
  if (fs && fs.length && /^image\//.test(fs[0].type)) { e.preventDefault(); addImages(fs); }
});
$('body').addEventListener('dragover', function (e) { e.preventDefault(); this.classList.add('drag'); });
$('body').addEventListener('dragleave', function () { this.classList.remove('drag'); });
$('body').addEventListener('drop', function (e) { e.preventDefault(); this.classList.remove('drag'); if (e.dataTransfer.files.length) addImages(e.dataTransfer.files); });
window.addEventListener('beforeunload', function (e) { if (dirty) { e.preventDefault(); e.returnValue = ''; } });

detectRepo(); loadSaved();
})();
"##;

pub async fn handler() -> Html<String> {
    let body = format!("<style>{}</style>{}<script>{}</script>", CSS, HTML, JS);
    Html(layout("Admin", "admin", &body))
}
