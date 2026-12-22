//! Portolano per Windows: la finestra WinUI 3. Impaginazione e testi stanno in `portolano-nucleo`.

// Nella versione finale niente finestra nera del terminale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod finestra;
#[cfg(windows)]
mod scorri;
#[cfg(windows)]
mod sistema;

#[cfg(windows)]
fn main() {
    finestra::avvia();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Questa è la finestra per Windows.");
}
