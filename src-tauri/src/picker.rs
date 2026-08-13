use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub struct AppState {
    pub picker_active: AtomicBool,
    pub current_color: Mutex<Option<RgbColor>>,
}

extern "C" {
    fn color_sampler_show(callback: extern "C" fn(bool, u8, u8, u8));
}

static APP_HANDLE: Mutex<Option<AppHandle>> = Mutex::new(None);

pub fn init_app_handle(app: AppHandle) {
    *APP_HANDLE.lock().unwrap() = Some(app);
}

extern "C" fn sampler_callback(success: bool, r: u8, g: u8, b: u8) {
    if let Some(app) = APP_HANDLE.lock().unwrap().as_ref() {
        let state = app.state::<AppState>();
        state.picker_active.store(false, Ordering::SeqCst);
        
        if success {
            let color = RgbColor { r, g, b };
            *state.current_color.lock().unwrap() = Some(color.clone());
            let _ = app.emit("picker://selected", color);
        } else {
            let _ = app.emit("picker://cancelled", ());
        }
    }
}

pub fn begin_native_sample(app: AppHandle) -> Result<(), crate::error::AppError> {
    let state = app.state::<AppState>();
    if state.picker_active.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Err(crate::error::AppError::PickerAlreadyActive);
    }
    
    unsafe {
        color_sampler_show(sampler_callback);
    }
    
    Ok(())
}
