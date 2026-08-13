mod commands;
mod error;
mod format;
mod picker;

use picker::AppState;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        if shortcut.matches(Modifiers::ALT | Modifiers::SUPER, Code::KeyC) {
                            let _ = commands::start_picker(app.clone(), app.state::<AppState>());
                        }
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            picker_active: AtomicBool::new(false),
            current_color: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_picker,
            commands::copy_color,
            commands::get_current_color
        ])
        .setup(|app| {
            picker::init_app_handle(app.handle().clone());
            
            let shortcut = Shortcut::new(Some(Modifiers::ALT | Modifiers::SUPER), Code::KeyC);
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            app.handle().global_shortcut().register(shortcut)?;
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
