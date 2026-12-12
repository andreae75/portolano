//! I testi comuni adattati al Mac: lì i tasti stanno nei menu, non nelle etichette.

use portolano_nucleo::{Testo, t};

/// Un testo comune senza il tasto tra parentesi: «Apri (Ctrl+O)» → «Apri».
pub fn c(testo: Testo) -> String {
    let s = t(testo);
    match s.rfind(" (") {
        Some(i) if s.ends_with(')') => s[..i].to_string(),
        _ => s.to_string(),
    }
}

/// La lingua del nucleo, per la barra dei menu di rustbox.
pub fn lingua() -> rustbox::Lingua {
    rustbox::Lingua::da_codice(portolano_nucleo::lingua::lingua().codice()).unwrap_or(rustbox::Lingua::En)
}
