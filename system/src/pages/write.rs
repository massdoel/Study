//! Halaman editor tulisan (client-side). Hasilnya di-unduh sebagai file .md
//! untuk di-commit lalu di-redeploy melalui GitHub Actions.

use super::layout::layout;
use axum::response::Html;

const WRITE_CSS: &str = r##"
.page { max-width: 1000px; margin: 0 auto; padding: 16px 24px 0; }
.page h1 { font-size: clamp(1.8rem, 4vw, 2.6rem); margin: 14px 0 10px; }
.page > p.lead { max-width: 560px; margin-bottom: 22px; line-height: 1.75; }
.grid { display: grid; grid-template-columns: 1fr 1fr; gap: 24px; align-items: start; }
@media (max-width: 768px) { .grid { grid-template-columns: 1fr; } }
.card { background: var(--glass-bg); border: 1px solid var(--glass-border); backdrop-filter: var(--glass-blur); border-radius: var(--radius-lg); padding: 20px; box-shadow: var(--shadow-md); }
.form-group { margin-bottom: 16px; }
.form-group label { display: block; font-size: 13px; font-weight: 600; color: var(--text-secondary); margin-bottom: 6px; }
input[type="text"], input[type="date"], textarea, .tags-input {
  width: 100%; padding: 10px 14px; border-radius: var(--radius-md); font: inherit; font-size: 14px;
  background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--glass-border);
}
textarea { min-height: 420px; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; resize: vertical; }
.toolbar { display: flex; gap: 6px; flex-wrap: wrap; margin-bottom: 10px; }
.toolbar button { padding: 6px 12px; border-radius: var(--radius-md); border: 1px solid var(--glass-border); background: var(--glass-bg); color: var(--text-secondary); font: inherit; font-size: 12.5px; cursor: pointer; }
.toolbar button:hover { background: var(--glass-hover); color: var(--text-primary); }
.preview { border: 1px solid var(--glass-border); border-radius: var(--radius-md); background: var(--bg-elevated); min-height: 420px; }
.preview-empty { color: var(--text-muted); text-align: center; padding-top: 140px; font-size: 14px; }
.preview img { max-width: 100%; border-radius: var(--radius-md); display: block; margin: 12px auto; }
.actions { display: flex; gap: 10px; flex-wrap: wrap; margin-top: 22px; }
.alert { padding: 10px 14px; border-radius: var(--radius-md); margin-bottom: 16px; font-size: 13.5px; display: none; }
.alert.ok { background: rgba(74,222,128,.12); color: var(--success); border: 1px solid rgba(74,222,128,.35); }
.alert.err { background: rgba(248,113,113,.12); color: var(--danger); border: 1px solid rgba(248,113,113,.35); }
.tag-chip { display: inline-block; padding: 4px 10px; border-radius: 999px; background: var(--accent-soft); color: var(--accent); border: 1px solid var(--accent-border); font-size: 12px; margin: 0 6px 6px 0; cursor: default; }
.tag-remove { margin-left: 6px; cursor: pointer; color: var(--text-muted); }
.tag-remove:hover { color: var(--danger); }
.modal { display: none; position: fixed; inset: 0; z-index: 2000; background: rgba(0,0,0,.55); backdrop-filter: blur(4px); align-items: center; justify-content: center; padding: 24px; }
.modal-content { background: var(--bg-layer); border: 1px solid var(--glass-border); border-radius: var(--radius-lg); width: 100%; max-width: 860px; max-height: 85vh; overflow: auto; padding: 24px; box-shadow: var(--shadow-md); }
.modal-content h3 { margin-top: 0; font-size: 1.35rem; }
.modal-close { position: absolute; top: 12px; right: 14px; font-size: 24px; line-height: 1; background: none; border: none; color: var(--text-muted); cursor: pointer; }
.modal-close:hover { color: var(--text-primary); }
#modalMd { width: 100%; min-height: 300px; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: 13px; background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--glass-border); border-radius: var(--radius-md); padding: 12px 14px; resize: vertical; }
.modal-actions { display: flex; gap: 10px; margin-top: 14px; flex-wrap: wrap; }
@media (max-width: 640px) { .modal-content { margin: 16px; padding: 16px; } }
"##;

const WRITE_JS: &str = r##"
(function () {
  var $ = function (sel) { return document.querySelector(sel); };

  var state = {
    title: '',
    date: new Date().toISOString().slice(0, 10),
    tags: [],
    body: '',
    images: {}
  };

  var els = {
    title: $('#inputTitle'),
    date: $('#inputDate'),
    tagsInput: $('#inputTags'),
    tagList: $('#tagList'),
    body: $('#inputBody'),
    preview: $('#preview'),
    previewEmpty: $('#previewEmpty'),
    btnSave: $('#btnSave'),
    btnDownload: $('#btnDownload'),
    btnClear: $('#btnClear'),
    alert: $('#alert'),
    imgInput: $('#imgInput'),
    btnImg: $('#btnImg')
  };

  function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;'); }

  function showAlert(msg, kind) {
    var a = els.alert;
    a.textContent = msg;
    a.className = 'alert ' + kind;
    a.style.display = 'block';
    setTimeout(function () { a.style.display = 'none'; }, 4000);
  }

  function loadDraft() {
    try {
      var raw = localStorage.getItem('write_draft');
      if (raw) {
        var d = JSON.parse(raw);
        if (d.title) state.title = d.title;
        if (d.date) state.date = d.date;
        if (Array.isArray(d.tags)) state.tags = d.tags;
        if (d.body) state.body = d.body;
        if (d.images) state.images = d.images;
      }
    } catch (e) {}
  }

  function saveDraft() {
    try { localStorage.setItem('write_draft', JSON.stringify(state)); } catch (e) {}
  }

  function syncFields() {
    els.title.value = state.title;
    els.date.value = state.date;
    els.tagsInput.value = '';
    renderTags();
    els.body.value = state.body;
    renderPreview();
  }

  function renderTags() {
    els.tagList.innerHTML = '';
    state.tags.forEach(function (tag, i) {
      var span = document.createElement('span');
      span.className = 'tag-chip';
      span.textContent = tag;
      var rem = document.createElement('span');
      rem.className = 'tag-remove';
      rem.textContent = '×';
      rem.onclick = (function (idx) { return function () { state.tags.splice(idx, 1); saveDraft(); renderTags(); }; })(i);
      span.appendChild(rem);
      els.tagList.appendChild(span);
    });
  }

  function addTag() {
    var v = els.tagsInput.value.trim();
    if (!v || state.tags.indexOf(v) > -1) { els.tagsInput.value = ''; return; }
    state.tags.push(v);
    els.tagsInput.value = '';
    saveDraft();
    renderTags();
  }

  function simpleMarkdown(md) {
    var html = md
      .replace(/^### (.*$)/gim, '<h3>$1</h3>')
      .replace(/^## (.*$)/gim, '<h2>$1</h2>')
      .replace(/^# (.*$)/gim, '<h1>$1</h1>')
      .replace(/\*\*(.*?)\*\*/gim, '<strong>$1</strong>')
      .replace(/\*(.*?)\*/gim, '<em>$1</em>')
      .replace(/^> (.*$)/gim, '<blockquote>$1</blockquote>')
      .replace(/!\[([^\]]*)\]\(([^)]+)\)/g, function (m, alt, src) {
        var actual = state.images[src] ? state.images[src] : src;
        return '<img src="' + esc(actual) + '" alt="' + esc(alt) + '" />';
      })
      .replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2">$1</a>')
      .replace(/^\- (.*$)/gim, '<li>$1</li>')
      .replace(/^\d+\. (.*$)/gim, '<li>$1</li>')
      .replace(/`([^`]+)`/gim, '<code>$1</code>');
    html = html.replace(/(<li>.*<\/li>(\n<li>.*<\/li>)*)/gim, function (m) {
      return '<ul>' + m.replace(/\n/g, '') + '</ul>';
    });
    html = html.replace(/\n\n+/g, '</p><p>');
    html = html.replace(/\n/g, '<br>');
    html = '<p>' + html + '</p>';
    html = html.replace(/<p><\/p>/g, '');
    return html;
  }

  function renderPreview() {
    if (state.body.trim()) {
      els.previewEmpty.style.display = 'none';
      els.preview.innerHTML = simpleMarkdown(state.body);
    } else {
      els.previewEmpty.style.display = 'block';
      els.preview.innerHTML = '';
    }
  }

  els.title.oninput = function () { state.title = this.value; saveDraft(); };
  els.date.onchange = function () { state.date = this.value; saveDraft(); };
  els.body.oninput = function () { state.body = this.value; saveDraft(); renderPreview(); };
  els.tagsInput.onkeydown = function (e) { if (e.key === 'Enter') { e.preventDefault(); addTag(); } };
  els.btnImg.onclick = function () { els.imgInput.click(); };
  els.imgInput.onchange = function () {
    var file = this.files && this.files[0];
    if (!file) return;
    if (!file.type.startsWith('image/')) { showAlert('Pilih file gambar.', 'err'); return; }
    if (file.size > 2 * 1024 * 1024) { showAlert('Gambar maksimal 2 MB.', 'err'); return; }
    var reader = new FileReader();
    reader.onload = function (e) {
      var name = prompt('Nama file gambar (mis. foto-1.png):', file.name.replace(/\.[^/.]+$/, ''));
      if (!name) return;
      var key = name + (file.type === 'image/png' ? '.png' : '.jpg');
      state.images[key] = e.target.result;
      var cursor = els.body.selectionStart;
      var text = els.body.value;
      els.body.value = text.slice(0, cursor) + '![Alt teks](' + key + ')\n' + text.slice(cursor);
      els.body.selectionStart = els.body.selectionEnd = cursor + '![Alt teks](' + key + ')\n'.length;
      state.body = els.body.value;
      saveDraft();
      renderPreview();
      showAlert('Gambar ditambahkan: ' + key, 'ok');
    };
    reader.readAsDataURL(file);
    this.value = '';
  };
  els.btnSave.onclick = function () {
    saveDraft();
    showAlert('Draft disimpan di browser (localStorage).', 'ok');
  };

  function buildMarkdown() {
    return [
      '---',
      'title: ' + esc(state.title),
      'date: ' + state.date,
      'tags: [' + state.tags.map(function (t) { return '"' + t + '"'; }).join(', ') + ']',
      'summary: ' + esc(state.body.split('\n')[0] || ''),
      'draft: true',
      '---',
      '',
      state.body
    ].join('\n');
  }

  els.btnDownload.onclick = function () {
    var md = buildMarkdown();
    var blob = new Blob([md], { type: 'text/markdown' });
    var url = URL.createObjectURL(blob);
    var a = document.createElement('a');
    a.href = url;
    a.download = (state.title || 'tulisan').toLowerCase().replace(/\s+/g, '-') + '.md';
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
    showAlert('File .md di-unduh. Commit ke content/ lalu redeploy untuk mempublish.', 'ok');
  };

  var modal = document.createElement('div');
  modal.className = 'modal';
  modal.innerHTML =
    '<div class="modal-content">' +
    '<button class="modal-close" id="modalClose">&times;</button>' +
    '<h3>Kirim ke GitHub</h3>' +
    '<p>Salin isi <code>.md</code> di bawah, buka repo GitHub kamu → folder <code>content/</code> → <b>Add file → Create new file</b> → nama file <code><i>slug</i>.md</code> → tempel isi → <b>Commit changes</b> → push. GitHub Actions akan merebuild otomatis dan tulisan akan muncul di web.</p>' +
    '<textarea id="modalMd" spellcheck="false" readonly></textarea>' +
    '<div class="modal-actions">' +
    '<button class="btn-ghost" id="modalCopy">Salin isi</button>' +
    '<button class="btn-ghost" id="modalClose2">Tutup</button>' +
    '</div>' +
    '</div>';
  document.body.appendChild(modal);

  var modalMd = $('#modalMd');
  var modalClose = $('#modalClose');
  var modalClose2 = $('#modalClose2');
  var modalCopy = $('#modalCopy');

  function openModal() {
    modalMd.value = buildMarkdown();
    modal.style.display = 'block';
  }
  function closeModal() { modal.style.display = 'none'; }

  els.btnDownload = els.btnDownload; // pasti ada
  var btnPublish = document.createElement('button');
  btnPublish.className = 'btn-primary';
  btnPublish.id = 'btnPublish';
  btnPublish.textContent = '⬆️ Kirim ke GitHub';
  btnPublish.onclick = openModal;
  els.btnDownload.parentNode.insertBefore(btnPublish, els.btnDownload.nextSibling);

  modalCopy.onclick = function () {
    modalMd.focus();
    modalMd.select();
    try {
      document.execCommand('copy');
      showAlert('Isi .md disalin. Tempel ke file baru di content/ di GitHub.', 'ok');
    } catch (e) { showAlert('Gagal menyalin. Salin manual dari kotak di atas.', 'err'); }
  };
  modalClose.onclick = closeModal;
  modalClose2.onclick = closeModal;
  window.addEventListener('click', function (e) { if (e.target === modal) closeModal(); });

  els.btnClear.onclick = function () {
    if (!confirm('Hapus semua isian draft?')) return;
    state = { title: '', date: new Date().toISOString().slice(0, 10), tags: [], body: '', images: {} };
    localStorage.removeItem('write_draft');
    syncFields();
  };

  loadDraft();
  syncFields();

  window.wrap = function (a, b) {
    var t = document.getElementById('inputBody');
    var s = t.selectionStart, e = t.selectionEnd, v = t.value;
    t.value = v.slice(0, s) + a + v.slice(s, e) + b + v.slice(e);
    t.selectionStart = t.selectionEnd = s + a.length + (e - s) + b.length;
    t.focus();
    t.oninput();
  };
})();
"##;

pub async fn handler() -> Html<String> {
    let mut body = String::new();
    body.push_str("<style>");
    body.push_str(WRITE_CSS);
    body.push_str("</style>");
    body.push_str(
        r##"<main class="page">
  <span class="label">Tulis Tulisan</span>
"##,
    );
    body.push_str("<h1>Editor Tulisan</h1>");
    body.push_str(r##"
  <p class="lead">Tulis catatan baru dengan Markdown. Gambar disisipkan sebagai data URL (self-contained).
     Unduh hasilnya sebagai file <code>.md</code>, commit ke repo, lalu redeploy via GitHub Actions.</p>

  <div class="grid">
    <div class="card">
      <div class="form-group">
        <label>Judul</label>
        <input id="inputTitle" type="text" placeholder="Masukkan judul tulisan"/>
      </div>
      <div class="form-group">
        <label>Tanggal</label>
        <input id="inputDate" type="date"/>
      </div>
      <div class="form-group">
        <label>Tag (tekan Enter setelah mengetik)</label>
        <input id="inputTags" type="text" placeholder="contoh: rust, algoritma"/>
        <div id="tagList"></div>
      </div>
      <div class="toolbar">
        <button type="button" onclick="wrap('**','**')">Bold</button>
        <button type="button" onclick="wrap('*','*')">Italic</button>
        <button type="button" onclick="wrap('# ','')">H1</button>
        <button type="button" onclick="wrap('## ','')">H2</button>
        <button type="button" onclick="wrap('> ','')">Quote</button>
        <button type="button" onclick="wrap('- ','')">List</button>
        <button type="button" onclick="wrap('`','`')">Kode</button>
        <button type="button" id="btnImg">🖼️ Gambar</button>
        <input id="imgInput" type="file" accept="image/*" style="display:none"/>
      </div>
      <div class="form-group" style="margin-bottom:0;">
        <label>Isi (Markdown)</label>
        <textarea id="inputBody" spellcheck="false"></textarea>
      </div>
      <div class="actions">
        <button class="btn-ghost" id="btnSave">💾 Simpan Draft</button>
        <button class="btn-primary" id="btnDownload">⬇️ Unduh .md</button>
        <button class="btn-ghost" id="btnClear">🗑️ Bersihkan</button>
      </div>
    </div>

    <div class="card preview">
      <div id="previewEmpty" class="preview-empty">Pratinjau akan muncul di sini…</div>
      <div id="preview"></div>
    </div>
  </div>

  <div id="alert" class="alert"></div>
</main>
"##);
    body.push_str("<script>");
    body.push_str(WRITE_JS);
    body.push_str("</script>");

    Html(layout("Tulis Tulisan", "write", &body))
}
