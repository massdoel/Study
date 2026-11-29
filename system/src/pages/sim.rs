// Komponen simulasi sorting yang dipakai bersama.
//
// Pola: halaman mendefinisikan `buildSteps(arr)` (JS) yang mengembalikan array langkah:
//   { arr: [...], marks: { indeks: 'comparing' | 'swapping' | 'key-elem' | 'sorted' }, msg: '...' }
// Lalu ENGINE_JS memutar langkah-langkah itu dan merender bar.

pub const SIM_CSS: &str = r##"
.sim-wrap { max-width: 980px; margin: 0 auto; padding: 16px 24px 0; }
.page-title { font-size: clamp(1.8rem, 4vw, 2.6rem); margin: 14px 0 12px; }
.card { padding: 26px; margin-bottom: 20px; }
.card h3 { margin-bottom: 10px; font-size: 17px; }
.card p { line-height: 1.75; }
.complexity-row { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; margin-top: 18px; }
.complexity-item { padding: 12px 14px; border-radius: var(--radius-md); background: var(--accent-soft); border: 1px solid var(--accent-border); }
.complexity-label { display: block; font-size: 12px; color: var(--text-secondary); }
.complexity-value { font-weight: 700; font-size: 17px; color: var(--accent); }

.sim-controls { display: flex; gap: 14px; flex-wrap: wrap; align-items: flex-end; margin-bottom: 16px; }
.input-group { flex: 1 1 260px; display: flex; flex-direction: column; gap: 6px; }
.speed-group { display: flex; flex-direction: column; gap: 6px; }
.sim-controls label { font-size: 12.5px; color: var(--text-secondary); }
.input-field, .speed-select {
  padding: 10px 14px; border-radius: var(--radius-md); font: inherit; font-size: 14px;
  background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--glass-border);
}
.btn-row { display: flex; gap: 10px; flex-wrap: wrap; margin-bottom: 24px; }

.viz-area { display: flex; align-items: flex-end; justify-content: center; gap: 8px; min-height: 230px; padding: 12px 8px; overflow-x: auto; }
.bar-wrap { display: flex; flex-direction: column; align-items: center; gap: 6px; }
.bar { width: 34px; border-radius: 8px 8px 4px 4px; background: var(--glass-active); border: 1px solid var(--glass-border); transition: height 200ms, background 200ms; }
.bar.comparing { background: var(--warning); border-color: transparent; }
.bar.swapping  { background: var(--danger);  border-color: transparent; }
.bar.key-elem  { background: var(--accent);  border-color: transparent; }
.bar.sorted    { background: var(--success); border-color: transparent; }
.bar-label { font-size: 12px; color: var(--text-secondary); font-variant-numeric: tabular-nums; }
.legend { display: flex; gap: 16px; flex-wrap: wrap; font-size: 12px; color: var(--text-secondary); margin-top: 6px; }
.legend i { display: inline-block; width: 10px; height: 10px; border-radius: 3px; margin-right: 6px; vertical-align: -1px; }
.step-log { margin-top: 18px; padding: 14px 16px; min-height: 48px; border-radius: var(--radius-md); background: var(--bg-elevated); border: 1px solid var(--glass-border); font-size: 13.5px; color: var(--text-secondary); }

.complexity-table { width: 100%; border-collapse: collapse; margin-top: 10px; font-size: 14px; }
.complexity-table th, .complexity-table td { text-align: left; padding: 10px 12px; border-bottom: 1px solid var(--glass-border); }
.complexity-table th { color: var(--text-secondary); font-weight: 500; font-size: 12.5px; }
pre.code { margin-top: 14px; padding: 16px; overflow-x: auto; border-radius: var(--radius-md); background: var(--bg-elevated); border: 1px solid var(--glass-border); font-size: 13px; line-height: 1.6; color: var(--text-primary); }
"##;

pub const LEGEND_HTML: &str = r##"
<div class="legend">
  <span><i style="background:var(--accent)"></i>key</span>
  <span><i style="background:var(--warning)"></i>dibandingkan</span>
  <span><i style="background:var(--danger)"></i>ditukar / digeser</span>
  <span><i style="background:var(--success)"></i>terurut</span>
</div>
"##;

pub const CONTROLS_HTML: &str = r##"
<div class="sim-controls">
  <div class="input-group">
    <label for="arrInput">Input Array (pisahkan dengan koma)</label>
    <input class="input-field" id="arrInput" type="text" value="38, 27, 43, 3, 9, 82, 10" placeholder="Contoh: 5, 2, 8, 1, 9"/>
  </div>
  <div class="speed-group">
    <label for="speedSel">Kecepatan</label>
    <select class="speed-select" id="speedSel">
      <option value="800">Lambat</option>
      <option value="400" selected>Normal</option>
      <option value="150">Cepat</option>
    </select>
  </div>
</div>
<div class="btn-row">
  <button class="btn-primary" id="btnRun" onclick="startSort()">Mulai Sorting</button>
  <button class="btn-ghost" onclick="resetSort()">Reset</button>
  <button class="btn-ghost" onclick="randomize()">Acak Data</button>
</div>
<div class="viz-area" id="vizArea" aria-live="polite"></div>
"##;

pub const ENGINE_JS: &str = r##"
var steps = [], stepIdx = 0, timer = null, maxVal = 1;

function parseInput() {
  return document.getElementById('arrInput').value.split(',')
    .map(function (s) { return parseInt(s.trim(), 10); })
    .filter(function (n) { return !isNaN(n); });
}
function randomize() {
  var len = 7 + Math.floor(Math.random() * 5), nums = [];
  for (var i = 0; i < len; i++) nums.push(Math.floor(Math.random() * 90) + 10);
  document.getElementById('arrInput').value = nums.join(', ');
  resetSort();
}
function renderBars(arr, marks) {
  var area = document.getElementById('vizArea');
  area.innerHTML = '';
  arr.forEach(function (v, i) {
    var wrap = document.createElement('div'); wrap.className = 'bar-wrap';
    var bar = document.createElement('div');
    bar.className = 'bar' + (marks && marks[i] ? ' ' + marks[i] : '');
    bar.style.height = Math.max(10, Math.round(Math.abs(v) / maxVal * 180)) + 'px';
    var lbl = document.createElement('div'); lbl.className = 'bar-label'; lbl.textContent = v;
    wrap.appendChild(bar); wrap.appendChild(lbl); area.appendChild(wrap);
  });
}
function resetSort() {
  clearTimeout(timer); steps = []; stepIdx = 0;
  var arr = parseInput();
  if (!arr.length) return;
  maxVal = Math.max.apply(null, arr.map(Math.abs).concat([1]));
  renderBars(arr, {});
  document.getElementById('stepLog').innerHTML = 'Tekan <strong>Mulai Sorting</strong> untuk memulai.';
  document.getElementById('btnRun').disabled = false;
}
function startSort() {
  var arr = parseInput();
  if (arr.length < 2) {
    document.getElementById('stepLog').innerHTML = '<strong>Masukkan minimal 2 angka.</strong>';
    return;
  }
  clearTimeout(timer);
  maxVal = Math.max.apply(null, arr.map(Math.abs).concat([1]));
  steps = buildSteps(arr);          // <- didefinisikan oleh halaman
  stepIdx = 0;
  document.getElementById('btnRun').disabled = true;
  runStep();
}
function runStep() {
  if (stepIdx >= steps.length) { document.getElementById('btnRun').disabled = false; return; }
  var s = steps[stepIdx++];
  renderBars(s.arr, s.marks);
  document.getElementById('stepLog').innerHTML = s.msg;
  timer = setTimeout(runStep, parseInt(document.getElementById('speedSel').value, 10));
}
window.addEventListener('DOMContentLoaded', resetSort);
"##;

/// Helper: tandai semua indeks 0..n sebagai 'sorted'.
pub const HELPERS_JS: &str = r##"
function allSorted(n) { var m = {}; for (var i = 0; i < n; i++) m[i] = 'sorted'; return m; }
function range(a, b, cls, m) { m = m || {}; for (var i = a; i < b; i++) m[i] = cls; return m; }
"##;
