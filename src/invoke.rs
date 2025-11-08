use serde::{Deserialize, Serialize};
// use leptos::task::spawn_local;
// use leptos::{ev::SubmitEvent, prelude::*};
// use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    async fn invoke(cmd: &str, args: JsValue) -> JsValue;

    // 没有参数的 invoke
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    async fn invoke_without_args(cmd: &str) -> JsValue;

}

// #[derive(Serialize, Deserialize)]
// struct GreetArgs<'a> {
//     name: &'a str,
// }

// pub async fn greet(name: &str) -> String {
//     let args = serde_wasm_bindgen::to_value(&GreetArgs { name }).unwrap();
//     // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
//     let new_msg = invoke("greet", args).await.as_string().unwrap();
//     new_msg
// }
#[derive(Clone, PartialEq)]
pub enum WindowState {
    Minimzed,
    Maximzed,
    Normal,
    Other,
}

#[derive(Serialize, Deserialize)]
struct SetWindowAlwaysOnTop {
    #[serde(rename = "alwaysOnTop")]
    always_on_top: bool,
}

impl std::fmt::Display for WindowState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WindowState::Minimzed => write!(f, "Minimzed"),
            WindowState::Maximzed => write!(f, "Maximzed"),
            WindowState::Normal => write!(f, "Normal"),
            WindowState::Other => write!(f, "Other"),
        }
    }
}

pub async fn minimize_window() -> JsValue {
    invoke_without_args("minimize_window").await
}

pub async fn maximize_window() -> JsValue {
    invoke_without_args("maximize_window").await
}

pub async fn unmaximize_window() -> JsValue {
    invoke_without_args("unmaximize_window").await
}

pub async fn set_window_always_on_top(always_on_top: bool) -> JsValue {
    let args = serde_wasm_bindgen::to_value(&SetWindowAlwaysOnTop { always_on_top }).unwrap();
    invoke("set_window_always_on_top", args).await
}

pub async fn is_window_always_on_top() -> bool {
    invoke_without_args("is_window_always_on_top")
        .await
        .as_bool()
        .unwrap()
}

pub async fn window_state() -> WindowState {
    let v = invoke_without_args("window_state").await.as_f64().unwrap() as i32;
    match v {
        1 => WindowState::Minimzed,
        2 => WindowState::Maximzed,
        3 => WindowState::Normal,
        _ => WindowState::Other,
    }
}

pub async fn close_window() -> JsValue {
    invoke_without_args("close_window").await
}

// #[component]
// pub fn App() -> impl IntoView {
//     let (name, set_name) = signal(String::new());
//     let (greet_msg, set_greet_msg) = signal(String::new());

//     let update_name = move |ev| {
//         let v = event_target_value(&ev);
//         set_name.set(v);
//     };

//     let greet = move |ev: SubmitEvent| {
//         ev.prevent_default();
//         spawn_local(async move {
//             let name = name.get_untracked();
//             if name.is_empty() {
//                 return;
//             }
//             let new_msg = greet(&name).await;
//             set_greet_msg.set(new_msg);
//         });
//     };

//     view! {
//         <main class="container">
//             <h1>"Welcome to Tauri + Leptos"</h1>

//             <div class="row">
//                 <a href="https://tauri.app" target="_blank">
//                     <img src="public/tauri.svg" class="logo tauri" alt="Tauri logo"/>
//                 </a>
//                 <a href="https://docs.rs/leptos/" target="_blank">
//                     <img src="public/leptos.svg" class="logo leptos" alt="Leptos logo"/>
//                 </a>
//             </div>
//             <p>"Click on the Tauri and Leptos logos to learn more."</p>

//             <form class="row" on:submit=greet>
//                 <input
//                     id="greet-input"
//                     placeholder="Enter a name..."
//                     on:input=update_name
//                 />
//                 <button type="submit">"Greet"</button>
//             </form>
//             <p>{ move || greet_msg.get() }</p>
//         </main>
//     }
// }
