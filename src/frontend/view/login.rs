use leptos::prelude::*;
use leptos::{component, view, IntoView};
use leptos_meta::Title;

#[component]
pub fn Login() -> impl IntoView {
    view! {
        <Title text="welcome admin, please enter !"/>
        <h1>"Welcome Admin!"</h1>
    }
}
