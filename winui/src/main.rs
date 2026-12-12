//! Portolano per Windows: la finestra WinUI 3. Impaginazione e testi stanno in `portolano-nucleo`.

// Nella versione finale niente finestra nera del terminale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod finestra;
#[cfg(windows)]
mod sistema;

#[cfg(windows)]
fn main() {
    // Prima la lingua regionale (come Rustabile): su Europa Windows è in inglese ma i formati in italiano.
    let mut lingue = vec![lingua_regionale()];
    lingue.extend(sys_locale::get_locales());
    portolano_nucleo::lingua::inizializza(&lingue);
    finestra::avvia();
}

#[cfg(windows)]
fn lingua_regionale() -> String {
    let mut nome = [0u16; 85];
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut nome) };
    String::from_utf16_lossy(&nome[..(n.max(1) - 1) as usize])
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Questa è la finestra per Windows.");
}
