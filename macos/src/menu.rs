//! La barra dei menu, come in ogni programma del Mac. I comandi senza destinatario
//! seguono la catena dei responder: PDFView fa lo zoom e la copia, la finestra lo
//! schermo intero, il delegato dell'applicazione apre e ricarica.

use objc2::rc::Retained;
use objc2::runtime::Sel;
use objc2::{MainThreadOnly, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSMenu, NSMenuItem};
use objc2_foundation::{MainThreadMarker, NSString};
use portolano_nucleo::Testo;

use crate::testi::{Mac, c, m};

fn voce(
    mtm: MainThreadMarker,
    titolo: &str,
    azione: Option<Sel>,
    tasto: &str,
    modificatori: NSEventModifierFlags,
) -> Retained<NSMenuItem> {
    let v = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(titolo),
            azione,
            &NSString::from_str(tasto),
        )
    };
    v.setKeyEquivalentModifierMask(modificatori);
    v
}

fn sottomenu(
    mtm: MainThreadMarker,
    barra: &NSMenu,
    titolo: &str,
    voci: &[Retained<NSMenuItem>],
) -> Retained<NSMenu> {
    let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(titolo));
    for v in voci {
        menu.addItem(v);
    }
    let cima = NSMenuItem::new(mtm);
    cima.setSubmenu(Some(&menu));
    barra.addItem(&cima);
    menu
}

pub fn crea(mtm: MainThreadMarker, app: &NSApplication) {
    let cmd = NSEventModifierFlags::Command;
    let separatore = || NSMenuItem::separatorItem(mtm);
    let barra = NSMenu::new(mtm);

    sottomenu(
        mtm,
        &barra,
        "Portolano",
        &[
            voce(mtm, &m(Mac::Informazioni), Some(sel!(orderFrontStandardAboutPanel:)), "", cmd),
            separatore(),
            voce(mtm, &m(Mac::Nascondi), Some(sel!(hide:)), "h", cmd),
            voce(
                mtm,
                &m(Mac::NascondiAltre),
                Some(sel!(hideOtherApplications:)),
                "h",
                cmd | NSEventModifierFlags::Option,
            ),
            voce(mtm, &m(Mac::MostraTutte), Some(sel!(unhideAllApplications:)), "", cmd),
            separatore(),
            voce(mtm, &m(Mac::Esci), Some(sel!(terminate:)), "q", cmd),
        ],
    );
    sottomenu(
        mtm,
        &barra,
        &m(Mac::Archivio),
        &[
            voce(mtm, &format!("{}…", c(Testo::Apri)), Some(sel!(apri:)), "o", cmd),
            voce(mtm, &c(Testo::Ricarica), Some(sel!(ricarica:)), "r", cmd),
            separatore(),
            voce(mtm, &m(Mac::Chiudi), Some(sel!(performClose:)), "w", cmd),
        ],
    );
    sottomenu(
        mtm,
        &barra,
        &m(Mac::Composizione),
        &[
            voce(mtm, &m(Mac::Copia), Some(sel!(copy:)), "c", cmd),
            voce(mtm, &m(Mac::SelezionaTutto), Some(sel!(selectAll:)), "a", cmd),
        ],
    );
    sottomenu(
        mtm,
        &barra,
        &m(Mac::Vista),
        &[
            voce(mtm, &c(Testo::Ingrandisci), Some(sel!(zoomIn:)), "+", cmd),
            voce(mtm, &c(Testo::Riduci), Some(sel!(zoomOut:)), "-", cmd),
            voce(mtm, &c(Testo::PaginaIntera), Some(sel!(adatta:)), "0", cmd),
            separatore(),
            voce(
                mtm,
                &c(Testo::SchermoIntero),
                Some(sel!(toggleFullScreen:)),
                "f",
                cmd | NSEventModifierFlags::Control,
            ),
        ],
    );
    let finestre = sottomenu(
        mtm,
        &barra,
        &m(Mac::Finestra),
        &[
            voce(mtm, &m(Mac::RiduciInDock), Some(sel!(performMiniaturize:)), "m", cmd),
            voce(mtm, &m(Mac::Zoom), Some(sel!(performZoom:)), "", cmd),
        ],
    );

    app.setMainMenu(Some(&barra));
    app.setWindowsMenu(Some(&finestre));
}
