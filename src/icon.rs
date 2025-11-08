use crate::invoke::{is_window_always_on_top, set_window_always_on_top};
use leptos::prelude::*;
#[component]
pub fn MinimzeIcon() -> impl IntoView {
    view! {
        <svg width="60" height="60" viewBox="0 0 60 60" class="v-icon">
            <circle cx="30" cy="30" r="28" fill="#2d3748" stroke="#4a5568" stroke-width="1"/>
            <line x1="15" y1="30" x2="45" y2="30" stroke="#68d391" stroke-width="3" stroke-linecap="round"/>
        </svg>
    }
}

#[component]
pub fn MaximzeIcon() -> impl IntoView {
    view! {
        <svg width="60" height="60" viewBox="0 0 60 60" class="v-icon">
            <circle cx="30" cy="30" r="28" fill="#2d3748" stroke="#4a5568" stroke-width="1"/>
            <rect x="15" y="15" width="30" height="30" rx="3" fill="none" stroke="#68d391" stroke-width="3"/>
        </svg>
    }
}

#[component]
pub fn UnMaximzeIcon() -> impl IntoView {
    view! {
        <svg width="60" height="60" viewBox="0 0 60 60" class="v-icon">
            <circle cx="30" cy="30" r="28" fill="#2d3748" stroke="#4a5568" stroke-width="1"/>
            <rect x="18" y="18" width="18" height="18" rx="2" fill="none" stroke="#68d391" stroke-width="3"/>
            <rect x="24" y="24" width="18" height="18" rx="2" fill="none" stroke="#68d391" stroke-width="3"/>
        </svg>
    }
}

#[component]
pub fn CloseIcon() -> impl IntoView {
    view! {
        <svg width="60" height="60" viewBox="0 0 60 60" class="v-icon">
            <circle cx="30" cy="30" r="28" fill="#2d3748" stroke="#4a5568" stroke-width="1"/>
            <line x1="18" y1="18" x2="42" y2="42" stroke="#fc8181" stroke-width="3" stroke-linecap="round"/>
            <line x1="18" y1="42" x2="42" y2="18" stroke="#fc8181" stroke-width="3" stroke-linecap="round"/>
        </svg>
    }
}

#[component]
pub fn ToggleOnTopIcon() -> impl IntoView {
    view! {
        <svg width="60" height="60" viewBox="0 0 60 60" class="v-icon">
            <circle cx="30" cy="30" r="28" fill="#2d3748" stroke="#4a5568" stroke-width="1"/>
            <path d="M 30 15 L 30 40 M 30 15 L 22 25 M 30 15 L 38 25" stroke="#68d391" stroke-width="3" stroke-linecap="round" fill="none"/>
            <circle cx="30" cy="35" r="5" fill="none" stroke="#68d391" stroke-width="3"/>
        </svg>
    }
}

#[component]
pub fn UnToggleOnTopIcon() -> impl IntoView {
    view! {
        <svg width="60" height="60" viewBox="0 0 60 60" class="v-icon">
            <circle cx="30" cy="30" r="28" fill="#2d3748" stroke="#4a5568" stroke-width="1"/>
            <path d="M 30 15 L 30 40 M 30 15 L 22 25 M 30 15 L 38 25" stroke="#68d391" stroke-width="3" stroke-linecap="round" fill="none"/>
            <circle cx="30" cy="35" r="5" fill="none" stroke="#68d391" stroke-width="3"/>
            <line x1="15" y1="45" x2="45" y2="15" stroke="#fc8181" stroke-width="3" stroke-linecap="round"/>
        </svg>
    }
}

#[component]
pub fn AutoToggleOnTopIcon() -> impl IntoView {
    let (is_al, set_is_al) = signal(false);
    view! {
        <button
            id="titlebar-toggle-on-topIcon"
            title="toggle-on-topIcon"
            aria-label="toggle-on-topIcon"
            on:click=move |_| {
                leptos::task::spawn_local(async move {
                    let is_al = is_window_always_on_top().await;
                    set_is_al.set(is_al);
                    set_window_always_on_top(!is_al).await;
                });
            }
        >
            <Show
                when=move || { is_al.get() }
                fallback=|| view! { <UnToggleOnTopIcon/> }
            >
                <ToggleOnTopIcon/>
            </Show>
        </button>
    }
}
