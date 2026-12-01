use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn dist() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<!doctype html>spike").unwrap();
    std::fs::write(dir.path().join("client_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
    dir
}

async fn get(dir: &tempfile::TempDir, uri: &str) -> axum::response::Response {
    server::app(dir.path().to_path_buf())
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn healthz_is_ok() {
    let dir = dist();
    assert_eq!(get(&dir, "/healthz").await.status(), StatusCode::OK);
}

#[tokio::test]
async fn root_serves_index_html() {
    let dir = dist();
    let response = get(&dir, "/").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"<!doctype html>spike");
}

#[tokio::test]
async fn wasm_has_wasm_content_type() {
    let dir = dist();
    let response = get(&dir, "/client_bg.wasm").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/wasm");
}

#[tokio::test]
async fn missing_file_is_404() {
    let dir = dist();
    assert_eq!(get(&dir, "/nope.js").await.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn wasm_is_served_precompressed_when_brotli_is_accepted() {
    let dir = dist();
    std::fs::write(dir.path().join("client_bg.wasm.br"), b"brotli-bytes").unwrap();
    let response = server::app(dir.path().to_path_buf())
        .oneshot(
            Request::get("/client_bg.wasm")
                .header(header::ACCEPT_ENCODING, "br, gzip")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.headers()[header::CONTENT_ENCODING], "br");
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/wasm");
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"brotli-bytes");
}
