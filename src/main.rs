use axum::{
    http::StatusCode,
    response::IntoResponse,
    routing::{get_service, post},
    Router,
};
use leptos::*;
use leptos_axum::{handle_server_fns, render_app_to_stream};
use tower_http::services::ServeDir;
use wol::App;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let conf = get_configuration(None)
        .await
        .expect("could not read configuration");
    let leptos_options = conf.leptos_options;
    let site_root = std::env::var("LEPTOS_SITE_ROOT").unwrap_or_else(|_| "site".to_string());
    let app = Router::new()
        .route("/api/*fn_name", post(handle_server_fns))
        .nest_service(
            "/pkg",
            get_service(ServeDir::new(format!("{site_root}/pkg"))).handle_error(static_file_error),
        )
        .nest_service(
            "/style",
            get_service(ServeDir::new(format!("{site_root}/style")))
                .handle_error(static_file_error),
        )
        .fallback(render_app_to_stream(
            leptos_options.clone(),
            || view! { <App/> },
        ));
    let addr = leptos_options.site_addr;
    println!("listening on http://{addr}");
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .expect("server failed");
}

async fn static_file_error(error: std::io::Error) -> impl IntoResponse {
    (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
}
