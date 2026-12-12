//! L'applicazione e la sua finestra. Senza documento: l'invito a trascinarne uno.
//! Con il documento: PDFView, le pagine una sotto l'altra come in Anteprima.
//! L'impaginazione gira su un altro thread; il risultato torna su quello principale.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, ClassType, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAlert, NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate,
    NSAutoresizingMaskOptions, NSBackingStoreType, NSButton, NSColor, NSDragOperation,
    NSDraggingInfo, NSFont, NSFontWeightSemibold, NSLayoutAttribute, NSModalResponseOK,
    NSOpenPanel, NSPasteboardTypeFileURL, NSProgressIndicator, NSProgressIndicatorStyle,
    NSStackView, NSTextField, NSUserInterfaceLayoutOrientation, NSView, NSWindow,
    NSWindowStyleMask,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSData, NSNotification, NSPoint, NSRect, NSSize, NSString, NSURL,
};
use objc2_pdf_kit::{PDFDisplayMode, PDFDocument, PDFView};
use portolano_nucleo::lingua::n_pagine;
use portolano_nucleo::{Documento, Testo, t};

use crate::testi::c;

/// Le estensioni che Portolano apre.
const ESTENSIONI: [&str; 3] = ["md", "markdown", "txt"];

struct Stato {
    finestra: Retained<NSWindow>,
    contenitore: Retained<Contenitore>,
    pdf: Option<Retained<PDFView>>,
    percorso: Option<PathBuf>,
    /// Cresce a ogni apertura: un'impaginazione superata da una più recente si scarta.
    giro: u64,
}

thread_local! {
    static STATO: RefCell<Option<Stato>> = const { RefCell::new(None) };
    /// File chiesti dal Finder prima che la finestra esista.
    static IN_ATTESA: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

define_class!(
    /// Il delegato dell'applicazione: avvio, «Apri con» dal Finder, e i comandi
    /// dei menu che riguardano il documento (sta in fondo alla catena dei responder).
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PortolanoDelegato"]
    struct Delegato;

    unsafe impl NSObjectProtocol for Delegato {}

    unsafe impl NSApplicationDelegate for Delegato {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn avviata(&self, _: &NSNotification) {
            let mtm = self.mtm();
            crea_finestra(mtm);
            let chiesto = IN_ATTESA
                .with_borrow_mut(Option::take)
                .or_else(|| std::env::args_os().nth(1).map(PathBuf::from));
            if let Some(p) = chiesto {
                apri(p);
            }
            NSApplication::sharedApplication(mtm).activate();
        }

        #[unsafe(method(application:openURLs:))]
        fn apri_dal_finder(&self, _: &NSApplication, urls: &NSArray<NSURL>) {
            if let Some(p) = urls.iter().find_map(|u| percorso_di(&u)) {
                apri_o_aspetta(p);
            }
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn chiudi_con_finestra(&self, _: &NSApplication) -> bool {
            true
        }
    }

    impl Delegato {
        #[unsafe(method(apri:))]
        fn comando_apri(&self, _: Option<&AnyObject>) {
            scegli(self.mtm());
        }

        #[unsafe(method(ricarica:))]
        fn comando_ricarica(&self, _: Option<&AnyObject>) {
            if let Some(p) = STATO.with_borrow(|s| s.as_ref().and_then(|s| s.percorso.clone())) {
                apri(p);
            }
        }

        #[unsafe(method(adatta:))]
        fn comando_adatta(&self, _: Option<&AnyObject>) {
            STATO.with_borrow(|s| {
                if let Some(pdf) = s.as_ref().and_then(|s| s.pdf.as_ref()) {
                    unsafe { pdf.setAutoScales(true) };
                }
            });
        }
    }
);

impl Delegato {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

define_class!(
    /// Il fondo della finestra: riceve i file trascinati e tiene la vista del momento.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PortolanoContenitore"]
    struct Contenitore;

    impl Contenitore {
        #[unsafe(method(draggingEntered:))]
        fn entra(&self, info: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            if file_trascinato(info).is_some() {
                NSDragOperation::Copy
            } else {
                NSDragOperation::None
            }
        }

        #[unsafe(method(performDragOperation:))]
        fn rilascia(&self, info: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            match file_trascinato(info) {
                Some(p) => {
                    apri(p);
                    true
                }
                None => false,
            }
        }
    }
);

impl Contenitore {
    fn new(mtm: MainThreadMarker, cornice: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        let v: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: cornice] };
        let tipi = NSArray::from_slice(&[unsafe { NSPasteboardTypeFileURL }]);
        v.registerForDraggedTypes(&tipi);
        v
    }

    /// Mette `vista` al posto di quella di prima.
    fn mostra(&self, vista: &NSView) {
        for vecchia in self.subviews().iter() {
            vecchia.removeFromSuperview();
        }
        self.addSubview(vista);
    }
}

fn percorso_di(url: &NSURL) -> Option<PathBuf> {
    url.path().map(|p| PathBuf::from(p.to_string()))
}

fn file_trascinato(info: &ProtocolObject<dyn NSDraggingInfo>) -> Option<PathBuf> {
    let tavola = info.draggingPasteboard();
    let classi = NSArray::from_slice(&[NSURL::class()]);
    let oggetti = unsafe { tavola.readObjectsForClasses_options(&classi, None) }?;
    oggetti
        .iter()
        .filter_map(|o| o.downcast::<NSURL>().ok())
        .find_map(|u| percorso_di(&u))
}

fn apri_o_aspetta(p: PathBuf) {
    if STATO.with_borrow(Option::is_some) {
        apri(p);
    } else {
        IN_ATTESA.set(Some(p));
    }
}

fn crea_finestra(mtm: MainThreadMarker) {
    let cornice = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(900.0, 1000.0));
    let stile = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable;
    let finestra = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            cornice,
            stile,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { finestra.setReleasedWhenClosed(false) };
    finestra.setTitle(&ns("Portolano"));
    finestra.setMinSize(NSSize::new(420.0, 360.0));
    finestra.center();
    // Posizione e misura si ricordano tra un'apertura e l'altra.
    finestra.setFrameAutosaveName(&ns("Portolano"));

    let contenitore = Contenitore::new(mtm, cornice);
    finestra.setContentView(Some(&contenitore));
    contenitore.mostra(&accoglienza(mtm, false, contenitore.bounds()));
    finestra.makeKeyAndOrderFront(None);

    STATO.set(Some(Stato {
        finestra,
        contenitore,
        pdf: None,
        percorso: None,
        giro: 0,
    }));
}

/// L'invito a trascinare un documento, o la rotellina mentre si impagina.
fn accoglienza(mtm: MainThreadMarker, impagino: bool, spazio: NSRect) -> Retained<NSView> {
    let pila = NSStackView::new(mtm);
    pila.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    pila.setAlignment(NSLayoutAttribute::CenterX);
    pila.setSpacing(12.0);
    if impagino {
        let ruota = NSProgressIndicator::new(mtm);
        ruota.setStyle(NSProgressIndicatorStyle::Spinning);
        unsafe { ruota.startAnimation(None) };
        pila.addArrangedSubview(&ruota);
        pila.addArrangedSubview(&NSTextField::labelWithString(&ns(t(Testo::Impagino)), mtm));
    } else {
        let titolo = NSTextField::labelWithString(&ns(t(Testo::TrascinaQui)), mtm);
        titolo.setFont(Some(&NSFont::systemFontOfSize_weight(22.0, unsafe {
            NSFontWeightSemibold
        })));
        let sotto = NSTextField::labelWithString(&ns(t(Testo::CosaApre)), mtm);
        sotto.setTextColor(Some(&NSColor::secondaryLabelColor()));
        let bottone = unsafe {
            NSButton::buttonWithTitle_target_action(
                &ns(t(Testo::ApriDocumento)),
                None,
                Some(sel!(apri:)),
                mtm,
            )
        };
        bottone.setKeyEquivalent(&ns("\r"));
        pila.addArrangedSubview(&titolo);
        pila.addArrangedSubview(&sotto);
        pila.addArrangedSubview(&bottone);
    }
    // Al centro della finestra, anche quando cambia misura.
    let misura = pila.fittingSize();
    let fondo = NSView::new(mtm);
    fondo.setFrame(spazio);
    let b = fondo.bounds();
    pila.setFrame(NSRect::new(
        NSPoint::new(
            (b.size.width - misura.width) / 2.0,
            (b.size.height - misura.height) / 2.0,
        ),
        misura,
    ));
    pila.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewMinXMargin
            | NSAutoresizingMaskOptions::ViewMaxXMargin
            | NSAutoresizingMaskOptions::ViewMinYMargin
            | NSAutoresizingMaskOptions::ViewMaxYMargin,
    );
    fondo.addSubview(&pila);
    riempi(&fondo);
    fondo
}

fn riempi(vista: &NSView) {
    vista.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );
}

/// La finestra di scelta del file, come foglio attaccato alla finestra.
fn scegli(mtm: MainThreadMarker) {
    let pannello = NSOpenPanel::openPanel(mtm);
    pannello.setMessage(Some(&ns(&c(Testo::DocumentiMarkdown))));
    pannello.setCanChooseDirectories(false);
    pannello.setAllowsMultipleSelection(false);
    #[allow(deprecated)]
    pannello.setAllowedFileTypes(Some(&NSArray::from_retained_slice(
        &ESTENSIONI.map(ns),
    )));
    if pannello.runModal() == NSModalResponseOK {
        if let Some(p) = pannello.URL().and_then(|u| percorso_di(&u)) {
            apri(p);
        }
    }
}

/// Impagina il file su un altro thread e intanto mostra la rotellina.
fn apri(percorso: PathBuf) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let giro = STATO.with_borrow_mut(|s| {
        let s = s.as_mut()?;
        s.giro += 1;
        s.percorso = Some(percorso.clone());
        if s.pdf.is_none() {
            s.contenitore.mostra(&accoglienza(mtm, true, s.contenitore.bounds()));
        }
        imposta_titolo(&s.finestra, &percorso, None);
        Some(s.giro)
    });
    let Some(giro) = giro else { return };
    std::thread::spawn(move || {
        let risultato = Documento::apri(&percorso)
            .and_then(|d| Ok((d.pdf()?, d.quante())))
            .map_err(|e| format!("{e:#}"));
        DispatchQueue::main().exec_async(move || mostra(giro, risultato));
    });
}

fn imposta_titolo(finestra: &NSWindow, percorso: &Path, pagine: Option<usize>) {
    let nome = percorso
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    finestra.setTitle(&ns(&nome));
    finestra.setSubtitle(&ns(&pagine.map(n_pagine).unwrap_or_default()));
    finestra.setRepresentedFilename(&ns(&percorso.to_string_lossy()));
}

/// Sul thread principale: il PDF pronto prende il posto di quello di prima,
/// restando alla stessa pagina e allo stesso zoom se si è ricaricato.
fn mostra(giro: u64, risultato: Result<(Vec<u8>, usize), String>) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    STATO.with_borrow_mut(|s| {
        let Some(s) = s.as_mut() else { return };
        if s.giro != giro {
            return;
        }
        let (dati, quante) = match risultato {
            Ok(r) => r,
            Err(e) => {
                if s.pdf.is_none() {
                    s.contenitore.mostra(&accoglienza(mtm, false, s.contenitore.bounds()));
                }
                let avviso = NSAlert::new(mtm);
                avviso.setMessageText(&ns(t(Testo::NonSiApre)));
                avviso.setInformativeText(&ns(&e));
                avviso.beginSheetModalForWindow_completionHandler(&s.finestra, None);
                return;
            }
        };
        let documento = unsafe {
            PDFDocument::initWithData(PDFDocument::alloc(), &NSData::with_bytes(&dati))
        };
        let Some(documento) = documento else { return };

        let pdf = match &s.pdf {
            Some(pdf) => pdf.clone(),
            None => {
                let pdf = unsafe { PDFView::initWithFrame(PDFView::alloc(mtm), s.contenitore.bounds()) };
                riempi(&pdf);
                unsafe {
                    pdf.setDisplayMode(PDFDisplayMode::SinglePageContinuous);
                    pdf.setDisplaysPageBreaks(true);
                    pdf.setAutoScales(true);
                }
                s.contenitore.mostra(&pdf);
                s.pdf = Some(pdf.clone());
                pdf
            }
        };
        let (pagina, zoom, adatta) = unsafe {
            let pagina = pdf
                .currentPage()
                .and_then(|p| pdf.document().map(|d| d.indexForPage(&p)));
            (pagina, pdf.scaleFactor(), pdf.autoScales())
        };
        unsafe {
            pdf.setDocument(Some(&documento));
            if adatta {
                pdf.setAutoScales(true);
            } else {
                pdf.setScaleFactor(zoom);
            }
            if let Some(p) = pagina.and_then(|i| documento.pageAtIndex(i.min(quante.saturating_sub(1)))) {
                pdf.goToPage(&p);
            }
        }
        s.finestra.makeFirstResponder(Some(&pdf));
        if let Some(p) = &s.percorso {
            imposta_titolo(&s.finestra, p, Some(quante));
        }
    });
}

pub fn avvia() {
    let mtm = MainThreadMarker::new().expect("Portolano parte dal thread principale");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let delegato = Delegato::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegato)));
    crate::menu::crea(mtm, &app);
    app.run();
}
