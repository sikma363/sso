mod db;
mod router;

#[tokio::main]
async fn main() {
    let app = router::routers();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
