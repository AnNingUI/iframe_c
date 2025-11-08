mod icon;
mod invoke;
use invoke::*;
use leptos::ev;
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlInputElement};

#[component]
fn App() -> impl IntoView {
    let (url, set_url) = signal(String::from("https://example.com"));
    let (show_navbar, set_show_navbar) = signal(false);
    let (win_state, set_win_state) = signal(invoke::WindowState::Normal);
    let pending_timeout: Rc<RefCell<Option<i32>>> = Rc::new(RefCell::new(None));
    // Esc 关闭 Navbar
    {
        if let Some(win) = window() {
            let key_closure = Closure::wrap(Box::new(move |ev: web_sys::KeyboardEvent| {
                if ev.key() == "Escape" {
                    set_show_navbar.set(false);
                }
            }) as Box<dyn FnMut(_)>);

            win.add_event_listener_with_callback("keydown", key_closure.as_ref().unchecked_ref())
                .ok();
            key_closure.forget();
        }
    }

    // 表单提交
    let handle_submit = {
        move |ev: ev::SubmitEvent| {
            ev.prevent_default();
            let current = url.get();
            let validated = if current.starts_with("http://") || current.starts_with("https://") {
                current
            } else {
                format!("https://{}", current)
            };
            set_url.set(validated);
        }
    };

    // 鼠标进入 Navbar
    let on_pointer_enter = {
        let pending_timeout = pending_timeout.clone();
        move |_ev: ev::PointerEvent| {
            if let Some(handle) = pending_timeout.borrow_mut().take() {
                if let Some(win) = window() {
                    win.clear_timeout_with_handle(handle);
                }
            }
            set_show_navbar.set(true);
        }
    };

    // 鼠标离开 Navbar
    let on_pointer_leave = {
        let pending_timeout = pending_timeout.clone();
        move |_ev: ev::PointerEvent| {
            if let Some(handle) = pending_timeout.borrow_mut().take() {
                if let Some(win) = window() {
                    win.clear_timeout_with_handle(handle);
                }
            }

            let cb = Closure::wrap(Box::new(move || {
                set_show_navbar.set(false);
            }) as Box<dyn FnMut()>);

            if let Some(h) = window().and_then(|win| {
                win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    cb.as_ref().unchecked_ref(),
                    350,
                )
                .ok()
            }) {
                *pending_timeout.borrow_mut() = Some(h);
                cb.forget();
            }
        }
    };

    // 输入更新 URL
    let on_input = {
        move |ev: web_sys::Event| {
            if let Some(target) = ev.target() {
                let input: HtmlInputElement = target.unchecked_into();
                set_url.set(input.value());
            }
        }
    };

    view! {
        <div class="app-container">
            <header
                class="titlebar"
                on:pointerenter=on_pointer_enter.clone()
                on:pointerleave=on_pointer_leave.clone()
                role="banner"
                aria-label="应用标题栏"
            >
                <div class="drag-region" data-tauri-drag-region aria-hidden="true"></div>

                <div class="title">
                    <span class="app-name">"Tiny Browser"</span>
                </div>

                <div class="controls" role="group" aria-label="窗口控制">
                    <icon::AutoToggleOnTopIcon />
                    <button
                        id="titlebar-minimize"
                        title="minimize"
                        aria-label="minimize"
                        on:click=move |_| {
                            leptos::task::spawn_local(async move {
                                let _ = minimize_window().await;
                            });
                        }
                    >
                        <icon::MinimzeIcon/>
                    </button>
                    <button
                        id="titlebar-maximize"
                        title="maximize"
                        aria-label="maximize"
                        on:click=move |_| {
                            leptos::task::spawn_local(async move {
                                let s = window_state().await;
                                match s {
                                    invoke::WindowState::Maximzed => {
                                        let _ = unmaximize_window().await;
                                        set_win_state.set(invoke::WindowState::Normal);
                                    },
                                    invoke::WindowState::Normal => {
                                        let _ = maximize_window().await;
                                        set_win_state.set(invoke::WindowState::Maximzed);
                                    },
                                    _                             => {}
                                }
                            });
                        }
                    >
                        <Show
                            when=move || { win_state.get() == invoke::WindowState::Maximzed }
                            fallback=|| view! { <icon::MaximzeIcon/> }
                        >
                            <icon::UnMaximzeIcon/>
                        </Show>
                    </button>
                    <button
                        id="titlebar-close"
                        title="close"
                        aria-label="close"
                        on:click=move |_| {
                            leptos::task::spawn_local(async move {
                                let _ = close_window().await;
                            });
                        }
                    >
                        <icon::CloseIcon/>
                    </button>
                </div>
            </header>

            <nav
                class:navbar=true
                class:navbar-hidden=move || !show_navbar.get()
                on:pointerenter=on_pointer_enter
                on:pointerleave=on_pointer_leave
                role="navigation"
                aria-label="URL 导航栏"
            >
                <form on:submit=handle_submit class="url-form" aria-label="地址表单">
                    <input
                        type="url"
                        inputmode="url"
                        class="url-input"
                        value=move || url.get()
                        on:input=on_input
                        placeholder="输入或粘贴 URL，按回车访问"
                        autocomplete="off"
                        aria-label="网站地址"
                    />
                </form>
            </nav>

            <main class="content" role="main">
                <iframe
                    class="browser-iframe"
                    src=move || url.get()
                    title=move || format!("浏览: {}", url.get())
                    allowfullscreen
                ></iframe>
            </main>
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App/> });
}
