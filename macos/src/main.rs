//! Portolano per Mac: una finestra AppKit nativa. Impaginazione e testi stanno in
//! `portolano-nucleo`, il contorno comune (menu, trascinamento, scelta dei file) in
//! `rustbox`; qui il documento impaginato arriva come PDF e lo mostra PDFKit, lo stesso
//! motore di Anteprima (testo selezionabile, collegamenti, zoom col pinch).

#[cfg(target_os = "macos")]
mod finestra;
#[cfg(target_os = "macos")]
mod testi;

#[cfg(target_os = "macos")]
fn main() {
    let lingua = rustbox::mac::lingua_del_mac("PORTOLANO_LINGUA");
    portolano_nucleo::lingua::inizializza(&[lingua.codice()]);
    finestra::avvia();
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Questa è la finestra per Mac.");
}
