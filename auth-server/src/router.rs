use axum::response::IntoResponse;

async fn handle_hello() -> impl IntoResponse {
    "heres of auth server, only handle autentication"
}

async fn handle_authorze() -> impl IntoResponse {
    "handle authorize"
}

async fn handle_login() -> impl IntoResponse {
    "handle login"
}

async fn handle_token() -> impl IntoResponse {
    "handle token"
}

async fn handle_userinfo() -> impl IntoResponse {
    "handle userinfo"
}

async fn handle_logout() -> impl IntoResponse {
    "handle logout"
}

pub fn routers() -> axum::Router {
    axum::Router::new()
        .route("/", axum::routing::get(handle_hello))
        .route("/authorize", axum::routing::get(handle_authorze))
        .route("/login", axum::routing::get(handle_login))
        .route("/token", axum::routing::get(handle_token))
        .route("/userinfo", axum::routing::get(handle_userinfo))
        .route("/logout", axum::routing::get(handle_logout))
}
