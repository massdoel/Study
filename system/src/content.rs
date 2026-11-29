//! Sistem konten: membaca file Markdown di folder `content/`, mem-parse front matter,
//! lalu mengubahnya menjadi HTML (lengkap dengan daftar isi).
//!
//! Format file `content/<slug>.md`:
//!
//! ```text
//! ---
//! title: Judul Catatan
//! date: 2026-11-27
//! tags: algoritma, rust
//! summary: Ringkasan satu kalimat (opsional)
//! draft: true            (opsional; draf hanya tampil di dev server)
//! ---
//! Isi catatan dalam Markdown...
//! ```

use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Selisih zona waktu dari UTC (jam) untuk menentukan "hari ini". 7 = WIB.
pub const UTC_OFFSET_HOURS: i64 = 7;

#[derive(Clone, Debug)]
pub struct TocItem {
    pub level: u8,
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Post {
    pub slug: String,
    pub title: String,
    pub date: String, // YYYY-MM-DD
    pub tags: Vec<String>,
    pub summary: String,
    pub draft: bool,
    pub html: String,
    pub toc: Vec<TocItem>,
    pub minutes: usize,
}

pub fn content_dir() -> PathBuf {
    PathBuf::from(std::env::var("CONTENT_DIR").unwrap_or_else(|_| "../content".to_string()))
}

/// Muat semua catatan, terbaru dulu. `include_drafts=false` untuk build produksi.
pub fn load(include_drafts: bool) -> Vec<Post> {
    let base = crate::base_path();
    let mut posts = Vec::new();
    let Ok(entries) = fs::read_dir(content_dir()) else {
        return posts;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let slug = path.file_stem().unwrap().to_string_lossy().to_string();
        let Ok(src) = fs::read_to_string(&path) else {
            continue;
        };
        let post = parse_post(&slug, &src, &base);
        if post.draft && !include_drafts {
            continue;
        }
        posts.push(post);
    }
    posts.sort_by(|a, b| b.date.cmp(&a.date).then(a.slug.cmp(&b.slug)));
    posts
}

/// Dev server: draf ikut tampil. Build produksi mengatur INCLUDE_DRAFTS=0.
pub fn load_default() -> Vec<Post> {
    load(
        std::env::var("INCLUDE_DRAFTS")
            .map(|v| v != "0")
            .unwrap_or(true),
    )
}

pub fn parse_post(slug: &str, src: &str, base: &str) -> Post {
    let src = src.replace("\r\n", "\n");
    let (meta, body) = split_front_matter(&src);
    let (html, toc, plain) = render_markdown(body, base);

    let title = meta
        .get("title")
        .cloned()
        .unwrap_or_else(|| slug.replace('-', " "));
    let tags = meta
        .get("tags")
        .map(|t| {
            t.trim_matches(|c| c == '[' || c == ']')
                .split(',')
                .map(|s| s.trim().trim_matches('"').to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let summary = meta.get("summary").cloned().unwrap_or_else(|| {
        let s: String = plain.chars().take(160).collect();
        if plain.chars().count() > 160 {
            format!("{}…", s.trim_end())
        } else {
            s
        }
    });
    let words = plain.split_whitespace().count();

    Post {
        slug: slug.to_string(),
        title,
        date: meta
            .get("date")
            .cloned()
            .unwrap_or_else(|| "1970-01-01".into()),
        tags,
        summary,
        draft: meta.get("draft").map(|v| v == "true").unwrap_or(false),
        html,
        toc,
        minutes: (words / 200).max(1),
    }
}

fn split_front_matter(src: &str) -> (HashMap<String, String>, &str) {
    let mut meta = HashMap::new();
    let Some(rest) = src.strip_prefix("---\n") else {
        return (meta, src);
    };
    let Some(end) = rest.find("\n---") else {
        return (meta, src);
    };
    for line in rest[..end].lines() {
        if let Some((k, v)) = line.split_once(':') {
            meta.insert(
                k.trim().to_lowercase(),
                v.trim().trim_matches('"').to_string(),
            );
        }
    }
    let body = rest[end + 4..].trim_start_matches('\n');
    (meta, body)
}

pub fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Markdown → (HTML, daftar isi, teks polos).
/// Link/gambar yang diawali "/" otomatis diberi BASE_PATH.
pub fn render_markdown(md: &str, base: &str) -> (String, Vec<TocItem>, String) {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let prefix = base.trim_end_matches('/');
    let fix = |url: CowStr<'_>| -> CowStr<'static> {
        if url.starts_with('/') && !url.starts_with("//") {
            CowStr::from(format!("{}{}", prefix, url))
        } else {
            CowStr::from(url.to_string())
        }
    };

    let mut events: Vec<Event<'static>> = Vec::new();
    let mut toc = Vec::new();
    let mut plain = String::new();
    let mut used: HashMap<String, usize> = HashMap::new();
    let mut iter = Parser::new_ext(md, opts).into_iter();

    while let Some(ev) = iter.next() {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                let n = level as u8;
                let mut inner: Vec<Event> = Vec::new();
                let mut text = String::new();
                for e in iter.by_ref() {
                    match &e {
                        Event::End(TagEnd::Heading(_)) => break,
                        Event::Text(t) | Event::Code(t) => text.push_str(t),
                        _ => {}
                    }
                    inner.push(e);
                }
                let mut inner_html = String::new();
                html::push_html(&mut inner_html, inner.into_iter());
                let mut base_id = slugify(&text);
                if base_id.is_empty() {
                    base_id = "bagian".into();
                }
                let count = used.entry(base_id.clone()).or_insert(0);
                let id = if *count == 0 {
                    base_id.clone()
                } else {
                    format!("{}-{}", base_id, count)
                };
                *count += 1;
                if n == 2 || n == 3 {
                    toc.push(TocItem {
                        level: n,
                        id: id.clone(),
                        text: text.clone(),
                    });
                }
                events.push(Event::Html(CowStr::from(format!(
                    "<h{n} id=\"{id}\">{inner_html}<a class=\"anchor\" href=\"#{id}\" aria-label=\"Tautan ke bagian ini\">#</a></h{n}>\n"
                ))));
                plain.push(' ');
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: fix(dest_url),
                    title: CowStr::from(title.to_string()),
                    id: CowStr::from(id.to_string()),
                }));
            }
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => {
                events.push(Event::Start(Tag::Image {
                    link_type,
                    dest_url: fix(dest_url),
                    title: CowStr::from(title.to_string()),
                    id: CowStr::from(id.to_string()),
                }));
            }
            other => {
                if let Event::Text(t) = &other {
                    plain.push_str(t);
                    plain.push(' ');
                }
                events.push(other.into_static());
            }
        }
    }

    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    (
        out,
        toc,
        plain.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// (tahun, bulan, hari) dari jumlah hari sejak 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

pub fn today() -> (i64, i64, i64) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    civil_from_days((secs + UTC_OFFSET_HOURS * 3600).div_euclid(86_400))
}

/// "2026-11-27" → "27 November 2026"
pub fn format_date(d: &str) -> String {
    const BULAN: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    let p: Vec<&str> = d.split('-').collect();
    if p.len() == 3 {
        if let (Ok(m), Ok(day)) = (p[1].parse::<usize>(), p[2].parse::<u32>()) {
            if (1..=12).contains(&m) {
                return format!("{} {} {}", day, BULAN[m - 1], p[0]);
            }
        }
    }
    d.to_string()
}
