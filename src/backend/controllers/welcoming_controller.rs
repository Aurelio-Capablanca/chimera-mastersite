use axum::{Json, extract::State};


use crate::ChimeraState;

pub async fn welcome_state_message(State(state_app) : State<ChimeraState>) -> Json<String> {
    let bootstrap_message = state_app.something.to_owned().to_string();
    Json(bootstrap_message)
}