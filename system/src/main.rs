use axum::{
    extract::Path,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use learning_notes::{content, pages};
use tower_http::{cors::CorsLayer, services::ServeDir};

async fn blog_archive() -> Html<String> {
    Html(pages::blog::archive_html(&content::load_default()))
}

async fn blog_post(Path(slug): Path<String>) -> Response {
    match pages::blog::post_html(&content::load_default(), &slug) {
        Some(html) => Html(html).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Html("<h1>404 — Catatan tidak ditemukan</h1>"),
        )
            .into_response(),
    }
}

#[tokio::main]
async fn main() {
    // Dev server membaca content/ di setiap request: simpan file .md lalu refresh browser.
    // Link di situs memakai trailing slash (/about/), jadi setiap route didaftarkan dua kali.
    let app = Router::new()
        .route("/", get(pages::home::handler))
        .route("/about", get(pages::about::handler))
        .route("/about/", get(pages::about::handler))
        .route("/mylearn", get(pages::mylearn::handler))
        .route("/mylearn/", get(pages::mylearn::handler))
        .route("/Insert-Sorting", get(pages::insert_sorting::handler))
        .route("/Insert-Sorting/", get(pages::insert_sorting::handler))
        .route("/Bubble-Sorting", get(pages::bubble_sorting::handler))
        .route("/Bubble-Sorting/", get(pages::bubble_sorting::handler))
        .route("/admin", get(pages::admin::handler))
        .route("/admin/", get(pages::admin::handler))
        .route("/blog", get(blog_archive))
        .route("/blog/", get(blog_archive))
        .route("/blog/:slug", get(blog_post))
        .route("/blog/:slug/", get(blog_post))
        .route("/tulis", get(pages::write::handler))
        .route("/tulis/", get(pages::write::handler))
        .nest_service(
            "/assets",
            ServeDir::new(content::content_dir().join("assets")),
        )
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running at http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
