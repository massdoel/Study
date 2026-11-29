use super::{layout::layout, sim::*};
use axum::response::Html;

const BUILD_STEPS: &str = r##"
function buildSteps(input) {
  var a = input.slice(), n = a.length, out = [];
  out.push({ arr: a.slice(), marks: {}, msg: 'Array awal: [' + a.join(', ') + ']' });
  for (var i = 1; i < n; i++) {
    var key = a[i], j = i - 1;
    var m = range(0, i, 'sorted'); m[i] = 'key-elem';
    out.push({ arr: a.slice(), marks: m, msg: 'Ambil <strong>key = ' + key + '</strong> (indeks ' + i + ')' });
    while (j >= 0 && a[j] > key) {
      var c = range(0, i, 'sorted'); c[j] = 'comparing';
      out.push({ arr: a.slice(), marks: c, msg: 'Bandingkan ' + a[j] + ' &gt; ' + key + ': ya, geser ' + a[j] + ' ke kanan' });
      a[j + 1] = a[j]; j--;
      var s = range(0, i + 1, 'sorted'); s[j + 2] = 'swapping';
      out.push({ arr: a.slice(), marks: s, msg: 'Elemen digeser ke indeks ' + (j + 2) });
    }
    a[j + 1] = key;
    var d = range(0, i + 1, 'sorted'); d[j + 1] = 'key-elem';
    out.push({ arr: a.slice(), marks: d, msg: 'Sisipkan key = ' + key + ' pada indeks ' + (j + 1) });
  }
  out.push({ arr: a.slice(), marks: allSorted(n), msg: '<strong>Selesai.</strong> Array terurut: [' + a.join(', ') + ']' });
  return out;
}
"##;

pub async fn handler() -> Html<String> {
    let body = format!(
        r##"
<style>{css}</style>
<main class="sim-wrap">
  <span class="label">Algoritma / Sorting</span>
  <h1 class="page-title">Insertion Sort</h1>

  <div class="card glass">
    <h3>Konsep</h3>
    <p>Insertion sort membangun bagian terurut satu elemen demi satu. Setiap elemen (<em>key</em>) diambil
       dari bagian yang belum terurut, lalu elemen yang lebih besar di sebelah kirinya digeser ke kanan
       sampai ditemukan posisi yang tepat untuk key.</p>
    <div class="complexity-row">
      <div class="complexity-item"><span class="complexity-label">Best</span><span class="complexity-value">O(n)</span></div>
      <div class="complexity-item"><span class="complexity-label">Average</span><span class="complexity-value">O(n&sup2;)</span></div>
      <div class="complexity-item"><span class="complexity-label">Worst</span><span class="complexity-value">O(n&sup2;)</span></div>
      <div class="complexity-item"><span class="complexity-label">Space</span><span class="complexity-value">O(1)</span></div>
    </div>
  </div>

  <div class="card glass">
    <h3>Simulasi Interaktif</h3>
    {controls}
    {legend}
    <div class="step-log" id="stepLog"></div>
  </div>

  <div class="card glass">
    <h3>Pseudocode</h3>
<pre class="code">untuk i = 1 sampai n-1:
    key = A[i]
    j = i - 1
    selama j &gt;= 0 dan A[j] &gt; key:
        A[j+1] = A[j]
        j = j - 1
    A[j+1] = key</pre>
  </div>
</main>
<script>{helpers}{build}{engine}</script>
"##,
        css = SIM_CSS,
        controls = CONTROLS_HTML,
        legend = LEGEND_HTML,
        helpers = HELPERS_JS,
        build = BUILD_STEPS,
        engine = ENGINE_JS,
    );
    Html(layout("Insertion Sort", "mylearn", &body))
}
