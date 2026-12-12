//! I testi che servono solo sul Mac (i menu), nelle sei lingue di Rustbox,
//! e i testi comuni adattati: sul Mac i tasti stanno nei menu, non nelle etichette.

use portolano_nucleo::lingua::{Lingua, lingua};
use portolano_nucleo::{Testo, t};

#[derive(Clone, Copy)]
pub enum Mac {
    Informazioni,
    Nascondi,
    NascondiAltre,
    MostraTutte,
    Esci,
    Archivio,
    Chiudi,
    Composizione,
    Copia,
    SelezionaTutto,
    Vista,
    Finestra,
    RiduciInDock,
    Zoom,
}

pub fn m(testo: Mac) -> String {
    use Lingua::*;
    use Mac::*;
    let l = lingua();
    let s = match testo {
        Informazioni => match l {
            It => "Informazioni su Portolano",
            En => "About Portolano",
            De => "Über Portolano",
            Es => "Acerca de Portolano",
            Fr => "À propos de Portolano",
            Pt => "Acerca do Portolano",
        },
        Nascondi => match l {
            It => "Nascondi Portolano",
            En => "Hide Portolano",
            De => "Portolano ausblenden",
            Es => "Ocultar Portolano",
            Fr => "Masquer Portolano",
            Pt => "Ocultar Portolano",
        },
        NascondiAltre => match l {
            It => "Nascondi altre",
            En => "Hide Others",
            De => "Andere ausblenden",
            Es => "Ocultar otros",
            Fr => "Masquer les autres",
            Pt => "Ocultar outros",
        },
        MostraTutte => match l {
            It => "Mostra tutte",
            En => "Show All",
            De => "Alle einblenden",
            Es => "Mostrar todo",
            Fr => "Tout afficher",
            Pt => "Mostrar tudo",
        },
        Esci => match l {
            It => "Esci da Portolano",
            En => "Quit Portolano",
            De => "Portolano beenden",
            Es => "Salir de Portolano",
            Fr => "Quitter Portolano",
            Pt => "Sair do Portolano",
        },
        Archivio => match l {
            It => "Archivio",
            En => "File",
            De => "Ablage",
            Es => "Archivo",
            Fr => "Fichier",
            Pt => "Ficheiro",
        },
        Chiudi => match l {
            It => "Chiudi",
            En => "Close",
            De => "Schließen",
            Es => "Cerrar",
            Fr => "Fermer",
            Pt => "Fechar",
        },
        Composizione => match l {
            It => "Composizione",
            En => "Edit",
            De => "Bearbeiten",
            Es => "Edición",
            Fr => "Édition",
            Pt => "Editar",
        },
        Copia => match l {
            It => "Copia",
            En => "Copy",
            De => "Kopieren",
            Es => "Copiar",
            Fr => "Copier",
            Pt => "Copiar",
        },
        SelezionaTutto => match l {
            It => "Seleziona tutto",
            En => "Select All",
            De => "Alles auswählen",
            Es => "Seleccionar todo",
            Fr => "Tout sélectionner",
            Pt => "Selecionar tudo",
        },
        Vista => match l {
            It => "Vista",
            En => "View",
            De => "Darstellung",
            Es => "Visualización",
            Fr => "Présentation",
            Pt => "Visualização",
        },
        Finestra => match l {
            It => "Finestra",
            En => "Window",
            De => "Fenster",
            Es => "Ventana",
            Fr => "Fenêtre",
            Pt => "Janela",
        },
        RiduciInDock => match l {
            It => "Contrai",
            En => "Minimize",
            De => "Im Dock ablegen",
            Es => "Minimizar",
            Fr => "Placer dans le Dock",
            Pt => "Minimizar",
        },
        Zoom => match l {
            It => "Ingrandisci finestra",
            En => "Zoom",
            De => "Zoomen",
            Es => "Zoom",
            Fr => "Réduire/agrandir",
            Pt => "Zoom",
        },
    };
    s.to_string()
}

/// Un testo comune senza il tasto tra parentesi: «Apri (Ctrl+O)» → «Apri».
pub fn c(testo: Testo) -> String {
    let s = t(testo);
    match s.rfind(" (") {
        Some(i) if s.ends_with(')') => s[..i].to_string(),
        _ => s.to_string(),
    }
}
