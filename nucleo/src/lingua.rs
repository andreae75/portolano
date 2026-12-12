//! Traduzioni dell'interfaccia: italiano, inglese, tedesco, spagnolo, francese,
//! portoghese (europeo), come negli altri programmi di Rustbox.
//!
//! La lingua si sceglie da quella del sistema (la finestra la passa a
//! `inizializza`); se non è una delle sei si usa l'inglese.
//! Per provarne un'altra: `PORTOLANO_LINGUA=de`.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lingua {
    It,
    En,
    De,
    Es,
    Fr,
    Pt,
}

impl Lingua {
    fn da_codice(codice: &str) -> Option<Self> {
        match codice.get(..2)?.to_ascii_lowercase().as_str() {
            "it" => Some(Lingua::It),
            "en" => Some(Lingua::En),
            "de" => Some(Lingua::De),
            "es" => Some(Lingua::Es),
            "fr" => Some(Lingua::Fr),
            "pt" => Some(Lingua::Pt),
            _ => None,
        }
    }

    /// Il codice ISO, che Typst usa per la sillabazione e le virgolette.
    pub fn codice(self) -> &'static str {
        match self {
            Lingua::It => "it",
            Lingua::En => "en",
            Lingua::De => "de",
            Lingua::Es => "es",
            Lingua::Fr => "fr",
            Lingua::Pt => "pt",
        }
    }
}

static LINGUA: OnceLock<Lingua> = OnceLock::new();

/// Sceglie la lingua, una volta sola, all'avvio: la variabile `PORTOLANO_LINGUA`,
/// poi quelle del sistema in ordine di preferenza.
pub fn inizializza<S: AsRef<str>>(di_sistema: &[S]) {
    LINGUA.get_or_init(|| {
        std::env::var("PORTOLANO_LINGUA")
            .ok()
            .and_then(|v| Lingua::da_codice(&v))
            .or_else(|| {
                di_sistema
                    .iter()
                    .find_map(|nome| Lingua::da_codice(nome.as_ref()))
            })
            .unwrap_or(Lingua::En)
    });
}

pub fn lingua() -> Lingua {
    LINGUA.get().copied().unwrap_or(Lingua::En)
}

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
