use super::{layout::layout, sim::*};
use axum::response::Html;

const BUILD_STEPS: &str = r##"
function buildSteps(input) {
  var a = input.slice(), n = a.length, out = [];
  out.push({ arr: a.slice(), marks: {}, msg: 'Array awal: [' + a.join(', ') + ']' });
  for (var i = 0; i < n - 1; i++) {
    var swapped = false;
    for (var j = 0; j < n - 1 - i; j++) {
      var c = range(n - i, n, 'sorted', {}); c[j] = 'comparing'; c[j + 1] = 'comparing';
      out.push({ arr: a.slice(), marks: c, msg: 'Bandingkan ' + a[j] + ' dan ' + a[j + 1] });
      if (a[j] > a[j + 1]) {
        var t = a[j]; a[j] = a[j + 1]; a[j + 1] = t; swapped = true;
        var s = range(n - i, n, 'sorted', {}); s[j] = 'swapping'; s[j + 1] = 'swapping';
        out.push({ arr: a.slice(), marks: s, msg: 'Tukar: ' + a[j + 1] + ' &gt; ' + a[j] + ', posisi dipertukarkan' });
      }
    }
    if (!swapped) {
      out.push({ arr: a.slice(), marks: allSorted(n), msg: 'Tidak ada pertukaran pada putaran ini, array sudah terurut.' });
      return out;
    }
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
  <h1 class="page-title">Bubble Sort</h1>

  <div class="card glass">
    <h3>Konsep</h3>
    <p>Bubble sort membandingkan dua elemen bertetangga dan menukarnya bila urutannya salah. Setiap putaran
       "menggelembungkan" elemen terbesar ke ujung kanan, sehingga bagian kanan makin lama makin terurut.
       Bila satu putaran penuh tidak menghasilkan pertukaran, proses bisa berhenti lebih awal.</p>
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
<pre class="code">untuk i = 0 sampai n-2:
    swapped = false
    untuk j = 0 sampai n-2-i:
        jika A[j] &gt; A[j+1]:
            tukar A[j] dan A[j+1]
            swapped = true
    jika tidak swapped: berhenti</pre>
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
    Html(layout("Bubble Sort", "mylearn", &body))
}
