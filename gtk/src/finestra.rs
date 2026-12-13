//! La finestra: le pagine una sotto l'altra su fondo scuro, come in un lettore PDF;
//! i comandi in una barra in fondo. La rotella scorre, Ctrl+rotella ingrandisce.
//! Impaginare un documento lungo richiede qualche secondo: lo fa un altro thread, e le
//! pagine arrivano nella finestra una alla volta, per non bloccarla.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use portolano_nucleo::lingua::n_pagine;
use portolano_nucleo::{Documento, Testo, t};

const APP_ID: &str = "io.github.andreae75.Portolano";
/// Pixel per punto tipografico: 2,5 = 180 dpi, nitido anche ingrandito di un po'.
const NITIDEZZA: f32 = 2.5;
/// Le pagine non si allargano oltre questa misura a zoom 100%, anche a finestra grande.
const LARGHEZZA_MASSIMA: f64 = 900.0;

const STILE: &str = "
window.portolano, .portolano-fondo { background: #282828; }
.portolano-pagina { box-shadow: 0 2px 8px rgba(0,0,0,0.6); background: white; }
.portolano-barra { background: #333333; color: #e6e6e6; padding: 4px 8px; }
.portolano-barra label, .portolano-barra button { color: #e6e6e6; }
.portolano-barra button:hover { background: rgba(255,255,255,0.12); }
.portolano-errore { background: #7a1f1f; color: white; padding: 8px 12px; }
.portolano-titolo { color: #f0f0f0; font-weight: 600; font-size: 22px; }
.portolano-sotto { color: #bebebe; }
";

/// Una pagina pronta da mostrare.
struct Pagina {
    png: Vec<u8>,
    /// In punti tipografici.
    larga: f64,
    alta: f64,
}

struct Visore {
    finestra: gtk::ApplicationWindow,
    schermate: gtk::Stack,
    pagine: gtk::Box,
    barra: gtk::CenterBox,
    titolo: gtk::Label,
    stato: gtk::Label,
    errore: gtk::Revealer,
    testo_errore: gtk::Label,
    percorso: RefCell<Option<PathBuf>>,
    /// L'ultimo file che si è aperto bene: se il prossimo non si apre, resta quello.
    buono: RefCell<Option<PathBuf>>,
    /// Le pagine già nella finestra, con la loro misura in punti.
    immagini: RefCell<Vec<(gtk::Picture, f64, f64)>>,
    /// Quelle arrivate dal thread e non ancora messe nella finestra.
    attese: RefCell<VecDeque<Pagina>>,
    /// 1 = le pagine larghe quanto la finestra (fino a `LARGHEZZA_MASSIMA`).
    zoom: Cell<f64>,
    /// La larghezza visibile dello scorrimento.
    larghezza: Cell<f64>,
    /// Cresce a ogni apertura: il risultato di un'apertura vecchia si butta.
    giro: Cell<u32>,
}

impl Visore {
    /// Impagina su un altro thread; il risultato lo raccoglie un timer.
    fn apri(self: &Rc<Self>, percorso: PathBuf) {
        self.giro.set(self.giro.get() + 1);
        let giro = self.giro.get();
        *self.percorso.borrow_mut() = Some(percorso.clone());
        self.errore.set_reveal_child(false);
        if self.immagini.borrow().is_empty() {
            self.schermate.set_visible_child_name("carico");
        }
        self.aggiorna_titolo();

        let (invia, ricevi) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = invia.send(impagina(&percorso));
        });
        let s = self.clone();
        glib::timeout_add_local(Duration::from_millis(80), move || match ricevi.try_recv() {
            Ok(risultato) => {
                if s.giro.get() == giro {
                    s.impaginato(risultato);
                }
                glib::ControlFlow::Break
            }
            Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
        });
    }

    fn impaginato(self: &Rc<Self>, risultato: Result<Vec<Pagina>, String>) {
        match risultato {
            Ok(pagine) => {
                *self.buono.borrow_mut() = self.percorso.borrow().clone();
                while let Some(figlio) = self.pagine.first_child() {
                    self.pagine.remove(&figlio);
                }
                self.immagini.borrow_mut().clear();
                let totale = pagine.len();
                *self.attese.borrow_mut() = pagine.into();
                self.stato.set_label(&self.testo_stato(totale));
                self.schermate.set_visible_child_name("pagine");
                // Una pagina per giro, perché decodificare tutte insieme bloccherebbe la finestra.
                let s = self.clone();
                let giro = self.giro.get();
                glib::idle_add_local(move || {
                    if s.giro.get() != giro {
                        return glib::ControlFlow::Break;
                    }
                    let Some(p) = s.attese.borrow_mut().pop_front() else {
                        return glib::ControlFlow::Break;
                    };
                    s.aggiungi(p);
                    glib::ControlFlow::Continue
                });
            }
            Err(e) => {
                let prima = self.immagini.borrow().is_empty();
                if !prima {
                    *self.percorso.borrow_mut() = self.buono.borrow().clone();
                    self.aggiorna_titolo();
                }
                self.testo_errore
                    .set_label(&format!("{}: {e}", t(Testo::NonSiApre)));
                self.errore.set_reveal_child(true);
                if prima {
                    self.schermate.set_visible_child_name("benvenuto");
                }
            }
        }
    }

    fn aggiungi(&self, p: Pagina) {
        let Ok(texture) = gdk::Texture::from_bytes(&glib::Bytes::from_owned(p.png)) else {
            return;
        };
        let figura = gtk::Picture::for_paintable(&texture);
        figura.set_can_shrink(true);
        figura.set_content_fit(gtk::ContentFit::Fill);
        figura.set_halign(gtk::Align::Center);
        figura.add_css_class("portolano-pagina");
        let scala = self.scala();
        figura.set_size_request((p.larga * scala) as i32, (p.alta * scala) as i32);
        self.pagine.append(&figura);
        self.immagini.borrow_mut().push((figura, p.larga, p.alta));
    }

    /// Pixel per punto: la pagina più larga riempie la finestra, lasciando un margine.
    fn scala(&self) -> f64 {
        let larga = self
            .immagini
            .borrow()
            .iter()
            .map(|(_, l, _)| *l)
            .chain(self.attese.borrow().iter().map(|p| p.larga))
            .fold(1.0, f64::max);
        let spazio = (self.larghezza.get() - 48.0).clamp(200.0, LARGHEZZA_MASSIMA);
        spazio / larga * self.zoom.get()
    }

    fn applica_zoom(&self) {
        let scala = self.scala();
        for (figura, larga, alta) in self.immagini.borrow().iter() {
            figura.set_size_request((larga * scala) as i32, (alta * scala) as i32);
        }
        let totale = self.immagini.borrow().len() + self.attese.borrow().len();
        self.stato.set_label(&self.testo_stato(totale));
    }

    fn zooma(&self, zoom: f64) {
        let zoom = zoom.clamp(0.4, 4.0);
        self.zoom.set(if (zoom - 1.0).abs() < 0.05 { 1.0 } else { zoom });
        self.applica_zoom();
    }

    fn testo_stato(&self, pagine: usize) -> String {
        if pagine == 0 {
            String::new()
        } else {
            format!("{} · {:.0}%", n_pagine(pagine), self.zoom.get() * 100.0)
        }
    }

    fn aggiorna_titolo(&self) {
        let nome = self
            .percorso
            .borrow()
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned());
        self.titolo.set_label(nome.as_deref().unwrap_or(""));
        self.finestra.set_title(Some(&match nome {
            Some(n) => format!("{n} — Portolano"),
            None => "Portolano".into(),
        }));
    }

    fn scegli(self: &Rc<Self>) {
        let filtro = gtk::FileFilter::new();
        filtro.set_name(Some(t(Testo::DocumentiMarkdown)));
        for estensione in ["md", "markdown", "txt"] {
            filtro.add_suffix(estensione);
        }
        let filtri = gio::ListStore::new::<gtk::FileFilter>();
        filtri.append(&filtro);
        let dialogo = gtk::FileDialog::builder()
            .title(t(Testo::ApriDocumento))
            .filters(&filtri)
            .build();
        let s = self.clone();
        dialogo.open(Some(&self.finestra), gio::Cancellable::NONE, move |r| {
            if let Some(file) = r.ok().and_then(|f| f.path()) {
                s.apri(file);
            }
        });
    }

    fn ricarica(self: &Rc<Self>) {
        let percorso = self.percorso.borrow().clone();
        if let Some(p) = percorso {
            self.apri(p);
        }
    }

    fn schermo_intero(&self, intero: bool) {
        if intero {
            self.finestra.fullscreen();
        } else {
            self.finestra.unfullscreen();
        }
        self.barra.set_visible(!intero);
    }
}

/// Il file impaginato, pagina per pagina in PNG.
fn impagina(percorso: &Path) -> Result<Vec<Pagina>, String> {
    let documento = Documento::apri(percorso).map_err(|e| format!("{e:#}"))?;
    Ok((0..documento.quante())
        .map(|i| {
            let (larga, alta) = documento.misure(i);
            Pagina {
                png: documento.immagine(i, NITIDEZZA),
                larga,
                alta,
            }
        })
        .collect())
}

fn pulsante(icona: &str, descrizione: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icona);
    b.set_tooltip_text(Some(descrizione));
    b.add_css_class("flat");
    b
}

/// La schermata di benvenuto: cosa si apre e il pulsante per aprirlo.
fn benvenuto() -> (gtk::Box, gtk::Button) {
    let titolo = gtk::Label::new(Some(t(Testo::TrascinaQui)));
    titolo.add_css_class("portolano-titolo");
    let sotto = gtk::Label::new(Some(t(Testo::CosaApre)));
    sotto.add_css_class("portolano-sotto");
    let apri = gtk::Button::with_label(t(Testo::ApriDocumento));
    apri.add_css_class("suggested-action");
    apri.set_halign(gtk::Align::Center);
    let b = gtk::Box::new(gtk::Orientation::Vertical, 12);
    b.set_valign(gtk::Align::Center);
    b.set_halign(gtk::Align::Center);
    b.append(&titolo);
    b.append(&sotto);
    b.append(&apri);
    (b, apri)
}

fn costruisci(app: &gtk::Application) -> Rc<Visore> {
    if let Some(display) = gdk::Display::default() {
        let stile = gtk::CssProvider::new();
        stile.load_from_string(STILE);
        gtk::style_context_add_provider_for_display(
            &display,
            &stile,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    // Le pagine, che scorrono.
    let pagine = gtk::Box::new(gtk::Orientation::Vertical, 16);
    pagine.set_margin_top(24);
    pagine.set_margin_bottom(24);
    pagine.set_margin_start(24);
    pagine.set_margin_end(24);
    let scorrimento = gtk::ScrolledWindow::new();
    scorrimento.set_child(Some(&pagine));
    scorrimento.set_vexpand(true);
    scorrimento.add_css_class("portolano-fondo");

    let (accoglienza, apri_grande) = benvenuto();
    let carico = gtk::Box::new(gtk::Orientation::Vertical, 12);
    carico.set_valign(gtk::Align::Center);
    carico.set_halign(gtk::Align::Center);
    let giro = gtk::Spinner::new();
    giro.set_spinning(true);
    giro.set_size_request(32, 32);
    let impagino = gtk::Label::new(Some(t(Testo::Impagino)));
    impagino.add_css_class("portolano-sotto");
    carico.append(&giro);
    carico.append(&impagino);

    let schermate = gtk::Stack::new();
    schermate.add_named(&accoglienza, Some("benvenuto"));
    schermate.add_named(&carico, Some("carico"));
    schermate.add_named(&scorrimento, Some("pagine"));
    schermate.set_vexpand(true);
    schermate.add_css_class("portolano-fondo");

    // L'errore, in cima, che si chiude con un clic.
    let testo_errore = gtk::Label::new(None);
    testo_errore.set_wrap(true);
    testo_errore.set_xalign(0.0);
    testo_errore.set_hexpand(true);
    testo_errore.set_selectable(true);
    let chiudi = gtk::Button::from_icon_name("window-close-symbolic");
    chiudi.add_css_class("flat");
    let riga_errore = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    riga_errore.add_css_class("portolano-errore");
    riga_errore.append(&testo_errore);
    riga_errore.append(&chiudi);
    let errore = gtk::Revealer::new();
    errore.set_child(Some(&riga_errore));

    // La barra in fondo: apri e titolo a sinistra, zoom al centro, il resto a destra.
    let apri = pulsante("document-open-symbolic", t(Testo::Apri));
    let titolo = gtk::Label::new(None);
    titolo.set_ellipsize(gtk::pango::EllipsizeMode::End);
    titolo.set_max_width_chars(30);
    titolo.set_margin_start(8);
    let a_sinistra = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    a_sinistra.append(&apri);
    a_sinistra.append(&titolo);

    let meno = pulsante("zoom-out-symbolic", t(Testo::Riduci));
    let stato = gtk::Label::new(None);
    stato.set_margin_start(8);
    stato.set_margin_end(8);
    let piu = pulsante("zoom-in-symbolic", t(Testo::Ingrandisci));
    let intera = pulsante("zoom-fit-best-symbolic", t(Testo::PaginaIntera));
    let al_centro = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    for w in [meno.upcast_ref::<gtk::Widget>(), stato.upcast_ref(), piu.upcast_ref(), intera.upcast_ref()] {
        al_centro.append(w);
    }

    let ricarica = pulsante("view-refresh-symbolic", t(Testo::Ricarica));
    let intero = pulsante("view-fullscreen-symbolic", t(Testo::SchermoIntero));
    let impostazioni = pulsante("preferences-system-symbolic", t(Testo::Impostazioni));
    let a_destra = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    a_destra.set_halign(gtk::Align::End);
    for b in [&ricarica, &intero, &impostazioni] {
        a_destra.append(b);
    }
    let barra = gtk::CenterBox::new();
    barra.set_start_widget(Some(&a_sinistra));
    barra.set_center_widget(Some(&al_centro));
    barra.set_end_widget(Some(&a_destra));
    barra.add_css_class("portolano-barra");

    let tutto = gtk::Box::new(gtk::Orientation::Vertical, 0);
    tutto.append(&errore);
    tutto.append(&schermate);
    tutto.append(&barra);

    let finestra = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Portolano")
        .default_width(900)
        .default_height(1000)
        .child(&tutto)
        .build();
    finestra.add_css_class("portolano");

    let v = Rc::new(Visore {
        finestra: finestra.clone(),
        schermate,
        pagine,
        barra,
        titolo,
        stato,
        errore: errore.clone(),
        testo_errore,
        percorso: RefCell::new(None),
        buono: RefCell::new(None),
        immagini: RefCell::new(Vec::new()),
        attese: RefCell::new(VecDeque::new()),
        zoom: Cell::new(1.0),
        larghezza: Cell::new(900.0),
        giro: Cell::new(0),
    });
    v.schermate.set_visible_child_name("benvenuto");

    // Collegamenti dei pulsanti.
    chiudi.connect_clicked(move |_| errore.set_reveal_child(false));
    let s = v.clone();
    apri.connect_clicked(move |_| s.scegli());
    let s = v.clone();
    apri_grande.connect_clicked(move |_| s.scegli());
    let s = v.clone();
    meno.connect_clicked(move |_| s.zooma(s.zoom.get() / 1.25));
    let s = v.clone();
    piu.connect_clicked(move |_| s.zooma(s.zoom.get() * 1.25));
    let s = v.clone();
    intera.connect_clicked(move |_| s.zooma(1.0));
    let s = v.clone();
    ricarica.connect_clicked(move |_| s.ricarica());
    let s = v.clone();
    intero.connect_clicked(move |_| s.schermo_intero(!s.finestra.is_fullscreen()));
    impostazioni.connect_clicked(|_| {
        rustbox::plancia::apri("portolano");
    });

    // Le pagine seguono la larghezza della finestra.
    let s = Rc::downgrade(&v);
    scorrimento.hadjustment().connect_page_size_notify(move |a| {
        let Some(s) = s.upgrade() else { return };
        if (a.page_size() - s.larghezza.get()).abs() > 1.0 && a.page_size() > 1.0 {
            s.larghezza.set(a.page_size());
            s.applica_zoom();
        }
    });

    // Ctrl+rotella ingrandisce; la rotella da sola scorre le pagine. Un controllo «scroll»
    // di GTK si prenderebbe anche la rotella senza Ctrl: qui si guardano gli eventi grezzi.
    let rotella = gtk::EventControllerLegacy::new();
    rotella.set_propagation_phase(gtk::PropagationPhase::Capture);
    let s = v.clone();
    rotella.connect_event(move |_, evento| {
        if evento.event_type() != gdk::EventType::Scroll
            || !evento.modifier_state().contains(gdk::ModifierType::CONTROL_MASK)
        {
            return glib::Propagation::Proceed;
        }
        let dy = match evento.downcast_ref::<gdk::ScrollEvent>() {
            Some(e) if e.direction() == gdk::ScrollDirection::Smooth => e.deltas().1,
            Some(e) if e.direction() == gdk::ScrollDirection::Up => -1.0,
            Some(e) if e.direction() == gdk::ScrollDirection::Down => 1.0,
            _ => return glib::Propagation::Proceed,
        };
        s.zooma(s.zoom.get() * if dy < 0.0 { 1.1 } else { 1.0 / 1.1 });
        glib::Propagation::Stop
    });
    scorrimento.add_controller(rotella);

    // Un file trascinato sulla finestra.
    let destinazione = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    let s = v.clone();
    destinazione.connect_drop(move |_, valore, _, _| {
        let Ok(lista) = valore.get::<gdk::FileList>() else {
            return false;
        };
        match lista.files().into_iter().find_map(|f| f.path()) {
            Some(p) => {
                s.apri(p);
                true
            }
            None => false,
        }
    });
    finestra.add_controller(destinazione);

    // Comandi da tastiera.
    let comandi: [(&str, &[&str], Box<dyn Fn(&Rc<Visore>)>); 7] = [
        ("apri", &["<Control>o"], Box::new(|s| s.scegli())),
        ("ricarica", &["F5"], Box::new(|s| s.ricarica())),
        ("zoom-piu", &["<Control>plus", "<Control>equal", "<Control>KP_Add"], Box::new(|s| s.zooma(s.zoom.get() * 1.25))),
        ("zoom-meno", &["<Control>minus", "<Control>KP_Subtract"], Box::new(|s| s.zooma(s.zoom.get() / 1.25))),
        ("zoom-via", &["<Control>0", "<Control>KP_0"], Box::new(|s| s.zooma(1.0))),
        ("intero", &["F11", "<Alt>Return"], Box::new(|s| s.schermo_intero(!s.finestra.is_fullscreen()))),
        ("esci", &["Escape"], Box::new(|s| {
            if s.finestra.is_fullscreen() {
                s.schermo_intero(false);
            }
        })),
    ];
    for (nome, tasti, fa) in comandi {
        let azione = gio::SimpleAction::new(nome, None);
        let s = v.clone();
        azione.connect_activate(move |_, _| fa(&s));
        finestra.add_action(&azione);
        app.set_accels_for_action(&format!("win.{nome}"), tasti);
    }

    v
}

pub fn avvia() -> glib::ExitCode {
    // «Solo una copia aperta» (Plancia): di base sì, e un secondo file va alla finestra già aperta.
    let una_copia = rustbox::impostazioni::una_copia(&rustbox::impostazioni::Ini::di(
        "portolano",
        "Portolano",
    ));
    let mut flags = gio::ApplicationFlags::HANDLES_OPEN;
    if !una_copia {
        flags |= gio::ApplicationFlags::NON_UNIQUE;
    }
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(flags)
        .build();

    let visore: Rc<RefCell<Option<Rc<Visore>>>> = Rc::new(RefCell::new(None));
    let ottieni = {
        let visore = visore.clone();
        move |app: &gtk::Application| -> Rc<Visore> {
            visore
                .borrow_mut()
                .get_or_insert_with(|| costruisci(app))
                .clone()
        }
    };
    let o = ottieni.clone();
    app.connect_activate(move |app| o(app).finestra.present());
    app.connect_open(move |app, file, _| {
        let v = ottieni(app);
        if let Some(p) = file.iter().find_map(|f| f.path()) {
            v.apri(p);
        }
        v.finestra.present();
    });
    app.run()
}
