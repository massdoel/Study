//! Halaman Catatan: arsip (/blog/) dan artikel (/blog/<slug>/).

use super::layout::layout;
use crate::base_path;
use crate::content::{esc, format_date, Post};

/// Kartu ringkas satu catatan (dipakai di Beranda & arsip).
pub fn post_card(p: &Post) -> String {
    let base = base_path();
    let tags: String = p
        .tags
        .iter()
        .map(|t| format!(r##"<span class="label">{}</span>"##, esc(t)))
        .collect::<Vec<_>>()
        .join(" ");
    let draft = if p.draft {
        r##"<span class="label draft">Draf</span> "##
    } else {
        ""
    };
    format!(
        r##"<a class="topic-card glass post-card" href="{base}blog/{slug}/" data-tags="{dtags}" data-text="{dtext}">
  <div class="post-tags">{draft}{tags}</div>
  <h3>{title}</h3>
  <p>{summary}</p>
  <div class="topic-meta">{date} · {min} menit baca</div>
</a>"##,
        base = base,
        slug = p.slug,
        dtags = esc(&p.tags.join("|").to_lowercase()),
        dtext = esc(&format!("{} {} {}", p.title, p.summary, p.tags.join(" ")).to_lowercase()),
        draft = draft,
        tags = tags,
        title = esc(&p.title),
        summary = esc(&p.summary),
        date = format_date(&p.date),
        min = p.minutes,
    )
}

const BLOG_CSS: &str = r##"
.page { max-width: 980px; margin: 0 auto; padding: 16px 24px 0; }
.page h1 { font-size: clamp(1.8rem, 4vw, 2.6rem); margin: 14px 0 10px; }
.page > p.lead { max-width: 560px; margin-bottom: 22px; line-height: 1.75; }
.post-tags { display: flex; gap: 6px; flex-wrap: wrap; min-height: 26px; }
.label.draft { background: rgba(251,191,36,.15); color: var(--warning); border-color: rgba(251,191,36,.35); }
.filters { display: flex; gap: 12px; flex-wrap: wrap; align-items: center; margin-bottom: 20px; }
.search {
  flex: 1 1 240px; padding: 10px 16px; border-radius: var(--radius-md); font: inherit; font-size: 14px;
  background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--glass-border);
}
.chips { display: flex; gap: 6px; flex-wrap: wrap; }
.chip {
  padding: 5px 12px; border-radius: 999px; cursor: pointer; font: inherit; font-size: 12.5px;
  background: var(--glass-bg); color: var(--text-secondary); border: 1px solid var(--glass-border);
}
.chip:hover { background: var(--glass-hover); }
.chip.on { background: var(--accent-soft); color: var(--accent); border-color: var(--accent-border); }
.empty { display: none; padding: 28px; text-align: center; color: var(--text-muted); }
"##;

pub fn archive_html(posts: &[Post]) -> String {
    let mut tags: Vec<String> = posts.iter().flat_map(|p| p.tags.clone()).collect();
    tags.sort_by_key(|t| t.to_lowercase());
    tags.dedup_by_key(|t| t.to_lowercase());
    let chips: String = tags
        .iter()
        .map(|t| {
            format!(
                r##"<button class="chip" data-tag="{}">{}</button>"##,
                esc(&t.to_lowercase()),
                esc(t)
            )
        })
        .collect();
    let cards: String = posts.iter().map(post_card).collect::<Vec<_>>().join("\n");
    let body = format!(
        r##"<style>{css}</style>
<main class="page">
  <span class="label">Catatan</span>
  <h1>Semua Catatan</h1>
  <p class="lead">Tulisan hasil belajar saya. Cari berdasarkan kata kunci atau pilih topik.</p>
  <div class="filters">
    <input class="search" id="q" type="search" placeholder="Cari catatan…" aria-label="Cari catatan"/>
    <div class="chips" id="chips">{chips}</div>
  </div>
  <div class="topic-grid" id="list">{cards}</div>
  <div class="empty glass" id="empty">Tidak ada catatan yang cocok.</div>
</main>
<script>
(function () {{
  var q = document.getElementById('q'), cards = [].slice.call(document.querySelectorAll('#list .post-card')),
      chips = [].slice.call(document.querySelectorAll('.chip')), active = '';
  function apply() {{
    var term = q.value.trim().toLowerCase(), shown = 0;
    cards.forEach(function (c) {{
      var okTag = !active || c.dataset.tags.split('|').indexOf(active) > -1;
      var okTxt = !term || c.dataset.text.indexOf(term) > -1;
      c.style.display = okTag && okTxt ? '' : 'none';
      if (okTag && okTxt) shown++;
    }});
    chips.forEach(function (b) {{ b.classList.toggle('on', b.dataset.tag === active); }});
    document.getElementById('empty').style.display = shown ? 'none' : 'block';
  }}
  chips.forEach(function (b) {{
    b.addEventListener('click', function () {{
      active = active === b.dataset.tag ? '' : b.dataset.tag;
      history.replaceState(null, '', active ? '#' + encodeURIComponent(active) : location.pathname);
      apply();
    }});
  }});
  q.addEventListener('input', apply);
  if (location.hash.length > 1) active = decodeURIComponent(location.hash.slice(1)).toLowerCase();
  apply();
}})();
</script>"##,
        css = BLOG_CSS,
        chips = chips,
        cards = cards,
    );
    layout("Catatan", "blog", &body)
}

const POST_CSS: &str = r##"
.post-layout { max-width: 980px; margin: 0 auto; padding: 16px 24px 0; display: grid; grid-template-columns: minmax(0, 1fr) 220px; gap: 40px; align-items: start; }
.post-head h1 { font-size: clamp(1.9rem, 4.5vw, 2.8rem); margin: 14px 0 12px; }
.post-meta { color: var(--text-muted); font-size: 13.5px; margin-bottom: 8px; }
.post-tags a { text-decoration: none; }
.post-layout > aside { align-self: stretch; }
.toc { position: sticky; top: 88px; padding: 16px; font-size: 13px; }
.toc-title { font-weight: 600; margin-bottom: 8px; color: var(--text-primary); }
.toc a { display: block; padding: 3px 0; color: var(--text-secondary); text-decoration: none; }
.toc a:hover { color: var(--accent); }
.toc a.l3 { padding-left: 14px; font-size: 12.5px; }

/* ===== Tipografi artikel ===== */
.prose { max-width: 70ch; font-size: 16.5px; line-height: 1.85; color: var(--text-primary); margin-top: 24px; }
.prose p, .prose ul, .prose ol, .prose blockquote, .prose pre, .prose table { margin: 0 0 1.25em; }
.prose p { color: var(--text-primary); }
.prose h2 { font-size: 1.55rem; margin: 2em 0 .6em; }
.prose h3 { font-size: 1.2rem; margin: 1.6em 0 .5em; }
.prose h2, .prose h3 { scroll-margin-top: 96px; }
.prose .anchor { margin-left: 8px; opacity: 0; text-decoration: none; font-weight: 400; }
.prose h2:hover .anchor, .prose h3:hover .anchor { opacity: .6; }
.prose ul, .prose ol { padding-left: 1.4em; }
.prose li { margin: .25em 0; }
.prose li > input[type=checkbox] { margin-right: 8px; }
.prose a { text-underline-offset: 3px; }
.prose blockquote { padding: 4px 18px; border-left: 3px solid var(--accent); background: var(--accent-soft); border-radius: 0 var(--radius-md) var(--radius-md) 0; }
.prose blockquote p { color: var(--text-secondary); margin: .6em 0; }
.prose code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; font-size: .88em; padding: .15em .4em; border-radius: 6px; background: var(--bg-elevated); border: 1px solid var(--glass-border); }
.prose pre { position: relative; padding: 16px 18px; overflow-x: auto; border-radius: var(--radius-md); background: var(--bg-elevated); border: 1px solid var(--glass-border); line-height: 1.6; }
.prose pre code { padding: 0; border: 0; background: none; font-size: 13.5px; }
.copy-btn { position: absolute; top: 8px; right: 8px; padding: 3px 10px; font: inherit; font-size: 12px; cursor: pointer; border-radius: 8px; border: 1px solid var(--glass-border); background: var(--glass-bg); color: var(--text-secondary); }
.copy-btn:hover { background: var(--glass-hover); }
.prose table { width: 100%; border-collapse: collapse; font-size: 14.5px; display: block; overflow-x: auto; }
.prose th, .prose td { text-align: left; padding: 9px 12px; border-bottom: 1px solid var(--glass-border); }
.prose th { color: var(--text-secondary); font-weight: 500; }
.prose img { max-width: 100%; border-radius: var(--radius-md); }
.prose hr { border: 0; border-top: 1px solid var(--glass-border); margin: 2em 0; }
.pager { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; max-width: 70ch; margin: 36px 0 0; }
.pager a { padding: 16px 18px; text-decoration: none; color: inherit; }
.pager small { display: block; color: var(--text-muted); font-size: 12px; margin-bottom: 4px; }
.pager .next { text-align: right; grid-column: 2; }
@media (max-width: 860px) { .post-layout { grid-template-columns: 1fr; } .toc { display: none; } }
"##;

pub fn post_html(posts: &[Post], slug: &str) -> Option<String> {
    let i = posts.iter().position(|p| p.slug == slug)?;
    let p = &posts[i];
    let base = base_path();

    let tags: String = p
        .tags
        .iter()
        .map(|t| {
            format!(
                r##"<a class="label" href="{base}blog/#{}">{}</a>"##,
                esc(&t.to_lowercase()),
                esc(t),
                base = base
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let draft = if p.draft {
        r##"<span class="label draft">Draf</span> "##
    } else {
        ""
    };

    let toc = if p.toc.is_empty() {
        String::new()
    } else {
        let links: String = p
            .toc
            .iter()
            .map(|t| {
                format!(
                    r##"<a class="l{}" href="#{}">{}</a>"##,
                    t.level,
                    t.id,
                    esc(&t.text)
                )
            })
            .collect();
        format!(
            r##"<aside><nav class="toc glass" aria-label="Daftar isi"><div class="toc-title">Daftar isi</div>{}</nav></aside>"##,
            links
        )
    };

    // posts terurut terbaru → lama; "berikutnya" (lebih baru) = i-1, "sebelumnya" = i+1
    let newer = if i > 0 { Some(&posts[i - 1]) } else { None };
    let older = posts.get(i + 1);
    let pager_item = |p: Option<&Post>, label: &str, cls: &str| -> String {
        match p {
            Some(p) => format!(
                r##"<a class="glass {cls}" href="{base}blog/{slug}/"><small>{label}</small><strong>{title}</strong></a>"##,
                cls = cls,
                base = base,
                slug = p.slug,
                label = label,
                title = esc(&p.title)
            ),
            None => "<span></span>".to_string(),
        }
    };
    let pager = format!(
        r##"<div class="pager">{}{}</div>"##,
        pager_item(older, "← Sebelumnya", "prev"),
        pager_item(newer, "Berikutnya →", "next")
    );

    let body = format!(
        r##"<style>{css}</style>
<div class="post-layout">
  <article>
    <header class="post-head">
      <div class="post-tags">{draft}{tags}</div>
      <h1>{title}</h1>
      <div class="post-meta">{date} · {min} menit baca</div>
    </header>
    <div class="prose">{content}</div>
    {pager}
  </article>
  {toc}
</div>
<script>
document.querySelectorAll('.prose pre').forEach(function (pre) {{
  var b = document.createElement('button');
  b.className = 'copy-btn'; b.type = 'button'; b.textContent = 'Salin';
  b.onclick = function () {{
    var t = pre.querySelector('code') ? pre.querySelector('code').innerText : pre.innerText;
    (navigator.clipboard ? navigator.clipboard.writeText(t) : Promise.reject()).then(function () {{
      b.textContent = 'Tersalin'; setTimeout(function () {{ b.textContent = 'Salin'; }}, 1400);
    }}).catch(function () {{ b.textContent = 'Gagal'; }});
  }};
  pre.appendChild(b);
}});
</script>"##,
        css = POST_CSS,
        draft = draft,
        tags = tags,
        title = esc(&p.title),
        date = format_date(&p.date),
        min = p.minutes,
        content = p.html,
        pager = pager,
        toc = toc,
    );
    Some(layout(&p.title, "blog", &body))
}
