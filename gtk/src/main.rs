//! Portolano per Linux: la finestra GTK4. Impaginazione e testi stanno in `portolano-nucleo`.

#[cfg(target_os = "linux")]
mod finestra;

#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    finestra::avvia()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Questa è la finestra per Linux.");
}
