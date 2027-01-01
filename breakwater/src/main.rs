#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::routing::{get, post};
    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use breakwater::app::*;
    use breakwater::auth::{auth_config, callback, health, load_session, logout, save_session, start_sign_in};

    let conf = get_configuration(None).unwrap();
    let mut leptos_options = conf.leptos_options;
    if let Ok(port) = std::env::var("PORT") {
        leptos_options.site_addr = format!("0.0.0.0:{port}")
            .parse()
            .expect("PORT must be a valid port");
    }
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/session", get(load_session).post(save_session))
        .route("/api/auth-config", get(auth_config))
        .route("/auth/start", post(start_sign_in))
        .route("/auth/callback", get(callback))
        .route("/auth/logout", post(logout))
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(leptos_options);

    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {}
