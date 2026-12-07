// ffi/mod.rs — Windows FFI Bindings
//
// Dichiarazioni FFI per API native Windows.
// Tutte le chiamate sono conditionali a cfg(windows) per cross-compilazione.

/// Ruota lo schermo (solo Windows)
#[cfg(windows)]
pub fn rotate_display(degrees: u32) -> Result<()> {
    // Placeholder: chiama ChangeDisplaySettingsExW tramite winapi
    Err("rotate_display not yet implemented — requires winapi")
}

/// Ottiene RSS del processo in MB (solo Windows)
#[cfg(windows)]
pub fn get_process_memory_mb() -> f64 {
    // Placeholder: chiama GetProcessMemoryInfo via winapi::memory
    0.0f64
}

/// Installa il companion come servizio Windows
#[cfg(windows)]
pub fn install_service() -> Result<()> {
    // Placeholder: usa windows-service crate
    Err("install_service not yet implemented")
}
