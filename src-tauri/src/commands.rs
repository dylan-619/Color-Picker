use crate::error::AppError;
use crate::format::{format_color, ColorFormat};
use crate::picker::{begin_native_sample, AppState, RgbColor};
use tauri::{AppHandle, State, Emitter};
use tauri_plugin_clipboard_manager::ClipboardExt;

#[tauri::command]
pub fn start_picker(app: AppHandle, _state: State<'_, AppState>) -> Result<(), AppError> {
    begin_native_sample(app)
}

#[tauri::command]
pub fn copy_color(
    format: ColorFormat,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<String, AppError> {
    let color = {
        let lock = state.current_color.lock().unwrap();
        lock.clone()
    };
    
    if let Some(c) = color {
        let text = format_color(&c, &format);
        if let Err(_) = app.clipboard().write_text(text.clone()) {
            return Err(AppError::ClipboardFailed);
        }
        let _ = app.emit("clipboard://copied", ());
        Ok(text)
    } else {
        Ok(String::new())
    }
}

#[tauri::command]
pub fn get_current_color(state: State<'_, AppState>) -> Option<RgbColor> {
    state.current_color.lock().unwrap().clone()
}
