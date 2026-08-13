#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Picker already active")]
    PickerAlreadyActive,
    #[error("Failed to start picker")]
    PickerStartFailed,
    #[error("Failed to write to clipboard")]
    ClipboardFailed,
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
