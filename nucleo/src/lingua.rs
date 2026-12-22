//! I testi dell'interfaccia nelle sei lingue di Rustbox. La lingua la sceglie
//! `rustbox::lingua` (Plancia o il sistema).

pub use rustbox::{Lingua, lingua};

/// Ogni testo dell'interfaccia ha una voce qui.
#[derive(Clone, Copy)]
pub enum Testo {
    TrascinaQui,
    CosaApre,
    ApriDocumento,
    Apri,
    Ricarica,
    SchermoIntero,
    Ingrandisci,
    Riduci,
    PaginaIntera,
    DocumentiMarkdown,
    NonSiApre,
    Impagino,
    Impostazioni,
    Indice,
    Indietro,
    Avanti,
}

pub fn t(testo: Testo) -> &'static str {
    use Lingua::*;
    use Testo::*;
    let l = lingua();
    match testo {
        TrascinaQui => match l {
            It => "Trascina qui un documento",
            En => "Drop a document here",
            De => "Dokument hierher ziehen",
            Es => "Arrastra aquí un documento",
            Fr => "Déposez un document ici",
            Pt => "Arraste para aqui um documento",
        },
        CosaApre => match l {
            It => "File Markdown (.md), impaginati come un libro.",
            En => "Markdown files (.md), laid out like a book.",
            De => "Markdown-Dateien (.md), gesetzt wie ein Buch.",
            Es => "Archivos Markdown (.md), maquetados como un libro.",
            Fr => "Fichiers Markdown (.md), mis en page comme un livre.",
            Pt => "Ficheiros Markdown (.md), paginados como um livro.",
        },
        ApriDocumento => match l {
            It => "Apri un documento…",
            En => "Open a document…",
            De => "Dokument öffnen…",
            Es => "Abrir un documento…",
            Fr => "Ouvrir un document…",
            Pt => "Abrir um documento…",
        },
        Apri => match l {
            It => "Apri (Ctrl+O)",
            En => "Open (Ctrl+O)",
            De => "Öffnen (Strg+O)",
            Es => "Abrir (Ctrl+O)",
            Fr => "Ouvrir (Ctrl+O)",
            Pt => "Abrir (Ctrl+O)",
        },
        Ricarica => match l {
            It => "Ricarica (F5)",
            En => "Reload (F5)",
            De => "Neu laden (F5)",
            Es => "Recargar (F5)",
            Fr => "Recharger (F5)",
            Pt => "Recarregar (F5)",
        },
        SchermoIntero => match l {
            It => "Schermo intero (F11)",
            En => "Full screen (F11)",
            De => "Vollbild (F11)",
            Es => "Pantalla completa (F11)",
            Fr => "Plein écran (F11)",
            Pt => "Ecrã inteiro (F11)",
        },
        Ingrandisci => match l {
            It => "Ingrandisci (Ctrl+)",
            En => "Zoom in (Ctrl+)",
            De => "Vergrößern (Strg+)",
            Es => "Ampliar (Ctrl+)",
            Fr => "Agrandir (Ctrl+)",
            Pt => "Ampliar (Ctrl+)",
        },
        Riduci => match l {
            It => "Riduci (Ctrl−)",
            En => "Zoom out (Ctrl−)",
            De => "Verkleinern (Strg−)",
            Es => "Reducir (Ctrl−)",
            Fr => "Réduire (Ctrl−)",
            Pt => "Reduzir (Ctrl−)",
        },
        PaginaIntera => match l {
            It => "Larghezza della finestra (Ctrl+0)",
            En => "Fit to window (Ctrl+0)",
            De => "An Fenster anpassen (Strg+0)",
            Es => "Ajustar a la ventana (Ctrl+0)",
            Fr => "Ajuster à la fenêtre (Ctrl+0)",
            Pt => "Ajustar à janela (Ctrl+0)",
        },
        DocumentiMarkdown => match l {
            It => "Documenti Markdown",
            En => "Markdown documents",
            De => "Markdown-Dokumente",
            Es => "Documentos Markdown",
            Fr => "Documents Markdown",
            Pt => "Documentos Markdown",
        },
        NonSiApre => match l {
            It => "Non riesco ad aprire il documento",
            En => "Can't open the document",
            De => "Das Dokument lässt sich nicht öffnen",
            Es => "No se puede abrir el documento",
            Fr => "Impossible d'ouvrir le document",
            Pt => "Não é possível abrir o documento",
        },
        Impagino => match l {
            It => "Impagino…",
            En => "Laying out…",
            De => "Wird gesetzt…",
            Es => "Maquetando…",
            Fr => "Mise en page…",
            Pt => "A paginar…",
        },
        Impostazioni => match l {
            It => "Impostazioni (Plancia)",
            En => "Settings (Plancia)",
            De => "Einstellungen (Plancia)",
            Es => "Ajustes (Plancia)",
            Fr => "Réglages (Plancia)",
            Pt => "Definições (Plancia)",
        },
        Indice => match l {
            It => "Indice (Ctrl+B)",
            En => "Contents (Ctrl+B)",
            De => "Inhalt (Strg+B)",
            Es => "Índice (Ctrl+B)",
            Fr => "Sommaire (Ctrl+B)",
            Pt => "Índice (Ctrl+B)",
        },
        Indietro => match l {
            It => "Indietro (Alt+←)",
            En => "Back (Alt+←)",
            De => "Zurück (Alt+←)",
            Es => "Atrás (Alt+←)",
            Fr => "Précédent (Alt+←)",
            Pt => "Anterior (Alt+←)",
        },
        Avanti => match l {
            It => "Avanti (Alt+→)",
            En => "Forward (Alt+→)",
            De => "Vorwärts (Alt+→)",
            Es => "Adelante (Alt+→)",
            Fr => "Suivant (Alt+→)",
            Pt => "Seguinte (Alt+→)",
        },
    }
}

/// «12 pagine»
pub fn n_pagine(n: usize) -> String {
    let uno = n == 1;
    match lingua() {
        Lingua::It => format!("{n} {}", if uno { "pagina" } else { "pagine" }),
        Lingua::En => format!("{n} {}", if uno { "page" } else { "pages" }),
        Lingua::De => format!("{n} {}", if uno { "Seite" } else { "Seiten" }),
        Lingua::Es => format!("{n} {}", if uno { "página" } else { "páginas" }),
        Lingua::Fr => format!("{n} {}", if uno { "page" } else { "pages" }),
        Lingua::Pt => format!("{n} {}", if uno { "página" } else { "páginas" }),
    }
}
