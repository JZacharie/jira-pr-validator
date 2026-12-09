use axum::{
    extract::Path,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "static/"]
struct StaticAssets;

pub async fn index() -> Response {
    serve_file("index.html", "no-cache")
}

pub async fn manifest() -> Response {
    serve_file("manifest.webmanifest", "no-cache")
}

pub async fn service_worker() -> Response {
    serve_file("sw.js", "no-cache")
}

pub async fn icon_svg() -> Response {
    serve_file("icon.svg", "public, max-age=86400")
}

pub async fn asset(Path(path): Path<String>) -> Response {
    let clean = path.trim_start_matches('/');
    if clean.contains("..") {
        return StatusCode::BAD_REQUEST.into_response();
    }
    serve_file(clean, "public, max-age=3600")
}

fn serve_file(path: &str, cache_control: &'static str) -> Response {
    match StaticAssets::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            let mut resp = (StatusCode::OK, content.data.into_owned()).into_response();
            let headers = resp.headers_mut();
            if let Ok(ct) = HeaderValue::from_str(mime.as_ref()) {
                headers.insert(header::CONTENT_TYPE, ct);
            }
            headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache_control));
            resp
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
