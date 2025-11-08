use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
// #[tauri::command]
// fn greet(name: &str) -> String {
//     format!("Hello, {}! You've been greeted from Rust!", name)
// }

#[tauri::command]
fn minimize_window(window: tauri::Window) -> tauri::Result<()> {
    window.minimize()
}

#[tauri::command]
fn maximize_window(window: tauri::Window) -> tauri::Result<()> {
    window.maximize()
}

#[tauri::command]
fn unmaximize_window(window: tauri::Window) -> tauri::Result<()> {
    window.unmaximize()
}

#[tauri::command]
fn close_window(window: tauri::Window) {
    window.app_handle().exit(0);
}

#[tauri::command]
fn set_window_always_on_top(window: tauri::Window, always_on_top: bool) -> tauri::Result<()> {
    window.set_always_on_top(always_on_top)
}

#[tauri::command]
fn window_state(window: tauri::Window) -> tauri::Result<i32> {
    if window.is_minimized().unwrap_or(false) {
        Ok(1)
    } else if window.is_maximized().unwrap_or(false) {
        Ok(2)
    } else {
        Ok(3) // 处于正常窗口状态
    }
}

#[tauri::command]
fn is_window_always_on_top(window: tauri::Window) -> tauri::Result<bool> {
    window.is_always_on_top()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            // greet,
            minimize_window,
            maximize_window,
            unmaximize_window,
            close_window,
            window_state,
            set_window_always_on_top,
            is_window_always_on_top
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
