pub mod frontend;
#[cfg(feature = "ssr")]
use std::sync::Arc;

use axum::extract::FromRef;
#[cfg(feature = "ssr")]
use leptos::config::LeptosOptions;
mod backend;
use crate::frontend::view::app::*;

#[derive(Clone, FromRef)]
struct ChimeraState {
    leptos_options: LeptosOptions,
    something: Arc<String>,
}

#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::routing::get;
    use axum::Router;
    use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;
    let chimera_state = ChimeraState {
        leptos_options: leptos_options,
        something: Arc::new("init Text for API controllers".to_string()),
    };
    // Generate the list of routes in your Leptos App
    let routes = generate_route_list(ChimeraApp);

    let app = Router::new()
        .route("/api/hello", get(|| async { "Hello from pure Axum!" }))
        .route("/api/warm_welcoming", get(backend::controllers::welcoming_controller::welcome_state_message))
        .leptos_routes_with_context(
            &chimera_state,
            routes,
            {
                let state = chimera_state.clone();
                move || provide_context(state.clone())
            },
            {
                let leptos_options_mv = chimera_state.leptos_options.clone();
                move || shell(leptos_options_mv.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler::<ChimeraState, _>(
            shell,
        ))
        .with_state(chimera_state);

    // run our app with hyper
    // `axum::Server` is a re-export of `hyper::Server`
    log!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:9091")
        .await
        .unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}
