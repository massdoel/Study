use learning_notes::content;
use learning_notes::pages::{
    about, admin, blog, bubble_sorting, home, insert_sorting, mylearn, write,
};
use std::fs;
use std::path::Path;

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else if entry.file_name() != ".gitkeep" {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Default untuk GitHub Pages; override dengan BASE_PATH=/nama-repo/
    if std::env::var("BASE_PATH").is_err() {
        std::env::set_var("BASE_PATH", "/Learning/");
    }
    // Draf tidak ikut diterbitkan
    std::env::set_var("INCLUDE_DRAFTS", "0");

    let out_dir = Path::new("docs");
    fs::create_dir_all(out_dir)?;

    let mut routes: Vec<(String, String)> = vec![
        ("index.html".into(), home::handler().await.0),
        ("about/index.html".into(), about::handler().await.0),
        ("mylearn/index.html".into(), mylearn::handler().await.0),
        ("admin/index.html".into(), admin::handler().await.0),
        ("Insert-Sorting/index.html".into(), insert_sorting::handler().await.0),
        ("Bubble-Sorting/index.html".into(), bubble_sorting::handler().await.0),
        ("tulis/index.html".into(), write::handler().await.0),
    ];

    // Catatan (Markdown → HTML)
    let posts = content::load(false);
    routes.push(("blog/index.html".into(), blog::archive_html(&posts)));
    for p in &posts {
        let html = blog::post_html(&posts, &p.slug).expect("slug harus ada");
        routes.push((format!("blog/{}/index.html", p.slug), html));
    }

    for (path, html) in routes {
        let full_path = out_dir.join(&path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&full_path, html)?;
        println!("Generated: {}", full_path.display());
    }

    // Gambar & file lampiran dari content/assets → docs/assets
    let assets = content::content_dir().join("assets");
    if assets.exists() {
        copy_dir(&assets, &out_dir.join("assets"))?;
        println!("Copied: assets");
    }

    fs::write(out_dir.join("404.html"), home::handler().await.0)?;
    println!("Generated: 404.html");
    fs::write(out_dir.join(".nojekyll"), "")?;
    println!("Generated: .nojekyll");
    println!("{} catatan diterbitkan.", posts.len());
    Ok(())
}
