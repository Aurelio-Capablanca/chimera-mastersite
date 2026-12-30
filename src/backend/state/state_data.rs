use std::sync::Arc;

use axum::extract::FromRef;
use leptos::config::LeptosOptions;

#[derive(Clone, FromRef)]
pub struct ChimeraState {
    pub leptos_options: LeptosOptions,
    pub something: Arc<String>,
}
