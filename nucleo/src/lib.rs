//! La parte comune di Portolano: il Markdown impaginato da Typst in pagine
//! come quelle di un PDF, e i testi dell'interfaccia nelle sei lingue.
//! Le finestre (WinUI su Windows, GTK4 su Linux e Mac) mostrano solo le pagine.

mod documento;
pub mod lingua;

pub use documento::{Collegamento, Documento, Titolo, ancora, cerca_ancora, decodifica};
pub use lingua::{Testo, t};
