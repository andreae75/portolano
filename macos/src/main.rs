//! Portolano per Mac: una finestra AppKit nativa. Impaginazione e testi stanno in
//! `portolano-nucleo`; qui il documento impaginato arriva come PDF e lo mostra PDFKit,
//! lo stesso motore di Anteprima (testo selezionabile, collegamenti, zoom col pinch).

#[cfg(target_os = "macos")]
mod finestra;
#[cfg(target_os = "macos")]
mod menu;
#[cfg(target_os = "macos")]
mod testi;

#[cfg(target_os = "macos")]
fn main() {
    portolano_nucleo::lingua::inizializza(&sys_locale::get_locales().collect::<Vec<_>>());
    finestra::avvia();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Questa è la finestra per Mac.");
}
