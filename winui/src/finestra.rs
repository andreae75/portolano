//! La finestra: le pagine una sotto l'altra su fondo scuro, come in un lettore PDF;
//! i comandi in una barra in fondo. La rotella scorre, Ctrl+rotella ingrandisce.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use portolano_nucleo::lingua::n_pagine;
use portolano_nucleo::{Documento, Testo, t};
use windows_reactor::*;

use crate::sistema::{self, Comando};

const SFONDO: Color = Color::argb(255, 40, 40, 40);
/// Pixel per punto tipografico: 2,5 = 180 dpi, nitido anche ingrandito di un po'.
const NITIDEZZA: f32 = 2.5;
/// Le pagine non si allargano oltre questa misura a zoom 100%, anche a finestra grande.
const LARGHEZZA_MASSIMA: f64 = 900.0;

/// Una pagina pronta da mostrare.
#[derive(Clone)]
struct Pagina {
    immagine: EncodedImage,
    /// In punti tipografici.
    larga: f64,
    alta: f64,
}

#[derive(Clone)]
enum Messaggio {
    /// Dalla tastiera o dalla rotella; `None` se l'ascolto è finito.
    Comando(Option<Comando>),
    /// Lo stesso comando, da un clic nella finestra.
    Clic(Comando),
    Pronta,
    Apri,
    Scelto(Option<PathBuf>),
    Rilasciato(DroppedData),
    Impaginato(Result<Vec<Pagina>, String>),
    ChiudiErrore,
    /// L'icona delle impostazioni: apre Plancia alla pagina di Portolano.
    Impostazioni,
}

struct Portolano {
    percorso: Option<PathBuf>,
    pagine: Vec<Pagina>,
    impagino: bool,
    errore: Option<String>,
    intero: bool,
    /// 1 = le pagine larghe quanto la finestra (fino a `LARGHEZZA_MASSIMA`).
    zoom: f64,
    /// Lo spazio della finestra, misurato quando serve.
    area: (f64, f64),
    comandi: Arc<Mutex<mpsc::Receiver<Comando>>>,
}

impl Portolano {
    /// Impagina su un altro thread: un documento lungo richiede qualche secondo.
    fn apri(&mut self, percorso: PathBuf, contesto: &ComponentContext<Self>) {
        self.percorso = Some(percorso.clone());
        self.impagino = true;
        self.errore = None;
        contesto.spawn_background(move |_| Messaggio::Impaginato(impagina(&percorso)));
    }

    fn zooma(&mut self, zoom: f64) {
        let zoom = zoom.clamp(0.4, 4.0);
        self.zoom = if (zoom - 1.0).abs() < 0.05 { 1.0 } else { zoom };
        if let Some(area) = sistema::area() {
            self.area = area;
        }
    }

    fn comando(&mut self, c: Comando, contesto: &ComponentContext<Self>) {
        match c {
            Comando::SchermoIntero => self.intero = sistema::schermo_intero(!self.intero),
            Comando::Esci => {
                if self.intero {
                    self.intero = sistema::schermo_intero(false);
                }
            }
            Comando::Apri => Self::scegli(contesto),
            Comando::Ricarica => {
                if let Some(p) = self.percorso.clone() {
                    self.apri(p, contesto);
                }
            }
            Comando::Rilasciato(percorso) => self.apri(percorso, contesto),
            Comando::ZoomPiu => self.zooma(self.zoom * 1.25),
            Comando::ZoomMeno => self.zooma(self.zoom / 1.25),
            Comando::ZoomVia => self.zooma(1.0),
        }
    }

    /// Aspetta il prossimo comando su un altro thread; ne arriva uno per giro.
    fn aspetta(contesto: &ComponentContext<Self>, comandi: &Arc<Mutex<mpsc::Receiver<Comando>>>) {
        let comandi = comandi.clone();
        contesto.spawn_background(move |_| {
            Messaggio::Comando(comandi.lock().ok().and_then(|rx| rx.recv().ok()))
        });
    }

    // La finestra di scelta gira su un altro thread: dentro il ciclo della finestra la farebbe rientrare in sé stessa.
    fn scegli(contesto: &ComponentContext<Self>) {
        contesto.spawn_background(|_| {
            Messaggio::Scelto(
                rfd::FileDialog::new()
                    .set_title(t(Testo::ApriDocumento))
                    .add_filter(t(Testo::DocumentiMarkdown), &["md", "markdown", "txt"])
                    .pick_file(),
            )
        });
    }

    fn pulsante(icona: Symbol, descrizione: &str, al_clic: Callback<()>) -> View {
        Button::new()
            .style(ButtonStyle::Subtle)
            .on_click(al_clic)
            .automation_name(descrizione)
            .content(SymbolIcon::new().symbol(icona))
            .tooltip(descrizione)
    }

    fn accoglienza(&self, vista: &mut ViewContext<Self>) -> View {
        if self.impagino {
            return StackPanel::new()
                .spacing(12.0)
                .horizontal_alignment(HorizontalAlignment::Center)
                .vertical_alignment(VerticalAlignment::Center)
                .children((
                    ProgressRing::new().is_active(true),
                    TextBlock::new()
                        .text(t(Testo::Impagino))
                        .foreground(Color::argb(255, 220, 220, 220)),
                ))
                .into();
        }
        StackPanel::new()
            .spacing(12.0)
            .horizontal_alignment(HorizontalAlignment::Center)
            .vertical_alignment(VerticalAlignment::Center)
            .children((
                TextBlock::new()
                    .text(t(Testo::TrascinaQui))
                    .font_size(22.0)
                    .font_weight(FontWeight::SEMI_BOLD)
                    .foreground(Color::argb(255, 240, 240, 240))
                    .horizontal_alignment(HorizontalAlignment::Center),
                TextBlock::new()
                    .text(t(Testo::CosaApre))
                    .foreground(Color::argb(255, 190, 190, 190))
                    .horizontal_alignment(HorizontalAlignment::Center),
                Button::new()
                    .style(ButtonStyle::Accent)
                    .on_click(vista.message(Messaggio::Apri))
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .content(t(Testo::ApriDocumento)),
            ))
            .into()
    }

    fn documento(&self) -> View {
        // A zoom 100% la pagina più larga riempie la finestra, lasciando un margine.
        let larga = self.pagine.iter().map(|p| p.larga).fold(1.0, f64::max);
        let spazio = (self.area.0 - 48.0).clamp(200.0, LARGHEZZA_MASSIMA);
        let scala = spazio / larga * self.zoom;
        let pagine = self.pagine.iter().enumerate().map(|(i, p)| {
            let pagina: View = Border::new()
                .background(Color::argb(255, 255, 255, 255))
                .horizontal_alignment(HorizontalAlignment::Center)
                .content(
                    Image::new()
                        .source_data(p.immagine.clone())
                        .stretch(Stretch::Fill)
                        .width(p.larga * scala)
                        .height(p.alta * scala),
                )
                .into();
            (i as u64, pagina)
        });
        ScrollViewer::new()
            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .content(
                StackPanel::new()
                    .spacing(16.0)
                    .margin(Thickness::new(24.0, 24.0, 24.0, 24.0))
                    .keyed_children(pagine),
            )
            .into()
    }

    fn barra(&self, vista: &mut ViewContext<Self>) -> View {
        let titolo = self
            .percorso
            .as_deref()
            .and_then(Path::file_name)
            .map_or(String::new(), |n| n.to_string_lossy().into_owned());
        let stato = if self.pagine.is_empty() {
            String::new()
        } else {
            format!(
                "{} · {:.0}%",
                n_pagine(self.pagine.len()),
                self.zoom * 100.0
            )
        };
        let cmd = |c: Comando| vista.message(Messaggio::Clic(c));
        Border::new()
            .grid_row(2)
            .background(ThemeBrush::SolidBackground)
            .padding(Thickness::new(8.0, 4.0, 8.0, 4.0))
            .content(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto, GridLength::STAR])
                    .children((
                        StackPanel::new()
                            .orientation(Orientation::Horizontal)
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                Self::pulsante(
                                    Symbol::OpenFile,
                                    t(Testo::Apri),
                                    vista.message(Messaggio::Apri),
                                ),
                                TextBlock::new()
                                    .text(titolo)
                                    .vertical_alignment(VerticalAlignment::Center)
                                    .margin(Thickness::new(8.0, 0.0, 0.0, 0.0))
                                    .text_trimming(TextTrimming::CharacterEllipsis)
                                    .max_lines(1)
                                    .max_width(260.0),
                            )),
                        StackPanel::new()
                            .orientation(Orientation::Horizontal)
                            .grid_column(1)
                            .spacing(4.0)
                            .children((
                                Self::pulsante(
                                    Symbol::ZoomOut,
                                    t(Testo::Riduci),
                                    cmd(Comando::ZoomMeno),
                                ),
                                TextBlock::new()
                                    .text(stato)
                                    .margin(Thickness::new(8.0, 0.0, 8.0, 0.0))
                                    .vertical_alignment(VerticalAlignment::Center),
                                Self::pulsante(
                                    Symbol::ZoomIn,
                                    t(Testo::Ingrandisci),
                                    cmd(Comando::ZoomPiu),
                                ),
                                Self::pulsante(
                                    Symbol::Page,
                                    t(Testo::PaginaIntera),
                                    cmd(Comando::ZoomVia),
                                ),
                            )),
                        StackPanel::new()
                            .orientation(Orientation::Horizontal)
                            .horizontal_alignment(HorizontalAlignment::Right)
                            .grid_column(2)
                            .children((
                                Self::pulsante(
                                    Symbol::Refresh,
                                    t(Testo::Ricarica),
                                    cmd(Comando::Ricarica),
                                ),
                                Self::pulsante(
                                    Symbol::FullScreen,
                                    t(Testo::SchermoIntero),
                                    cmd(Comando::SchermoIntero),
                                ),
                                Self::pulsante(
                                    Symbol::Setting,
                                    t(Testo::Impostazioni),
                                    vista.message(Messaggio::Impostazioni),
                                ),
                            )),
                    )),
            )
            .into()
    }
}

/// Il file impaginato, pagina per pagina in PNG.
fn impagina(percorso: &Path) -> Result<Vec<Pagina>, String> {
    let documento = Documento::apri(percorso).map_err(|e| format!("{e:#}"))?;
    Ok((0..documento.quante())
        .map(|i| {
            let (larga, alta) = documento.misure(i);
            Pagina {
                immagine: EncodedImage::new(documento.immagine(i, NITIDEZZA)),
                larga,
                alta,
            }
        })
        .collect())
}

impl Component for Portolano {
    type Input = ();
    type Message = Messaggio;

    fn create(_: &(), contesto: &ComponentContext<Self>) -> Self {
        let comandi = Arc::new(Mutex::new(sistema::ascolta()));
        Self::aspetta(contesto, &comandi);
        contesto.spawn_background(|_| {
            std::thread::sleep(Duration::from_millis(250));
            Messaggio::Pronta
        });
        let mut portolano = Portolano {
            percorso: None,
            pagine: Vec::new(),
            impagino: false,
            errore: None,
            intero: false,
            zoom: 1.0,
            area: (900.0, 1000.0),
            comandi,
        };
        if let Some(percorso) = std::env::args_os().nth(1) {
            portolano.apri(percorso.into(), contesto);
        }
        portolano
    }

    fn update(&mut self, messaggio: Messaggio, contesto: &ComponentContext<Self>) {
        match messaggio {
            Messaggio::Comando(Some(c)) => {
                self.comando(c, contesto);
                Self::aspetta(contesto, &self.comandi);
            }
            Messaggio::Clic(c) => self.comando(c, contesto),
            Messaggio::Comando(None) => {}
            Messaggio::Pronta => {
                rustbox::finestra::icona();
                rustbox::unica::aggancia(|file| {
                    if let Some(f) = file.into_iter().next() {
                        sistema::invia(Comando::Rilasciato(f.into()));
                    }
                });
                sistema::accetta_file();
                self.zooma(self.zoom);
            }
            Messaggio::Apri => Self::scegli(contesto),
            Messaggio::Scelto(Some(p)) => self.apri(p, contesto),
            Messaggio::Scelto(None) => {}
            Messaggio::Rilasciato(DroppedData::StorageItems(file)) => {
                if let Some(f) = file.into_iter().next() {
                    self.apri(f.path.into(), contesto);
                }
            }
            Messaggio::Rilasciato(_) => {}
            Messaggio::Impaginato(risultato) => {
                self.impagino = false;
                self.zooma(self.zoom);
                match risultato {
                    Ok(pagine) => self.pagine = pagine,
                    Err(e) => self.errore = Some(e),
                }
            }
            Messaggio::ChiudiErrore => self.errore = None,
            Messaggio::Impostazioni => {
                rustbox::plancia::apri("portolano");
            }
        }
    }

    fn view(&self, _: &(), vista: &mut ViewContext<Self>) -> View {
        vista.window_title(match self.percorso.as_deref().and_then(Path::file_name) {
            Some(n) => format!("{} — Portolano", n.to_string_lossy()),
            None => "Portolano".into(),
        });
        vista.window_visuals(WindowVisuals::new().client_size(900.0, 1000.0));

        let errore: View = match &self.errore {
            Some(e) => InfoBar::new()
                .severity(InfoBarSeverity::Error)
                .title(t(Testo::NonSiApre))
                .message(e.clone())
                .is_open(true)
                .is_closable(true)
                .on_closed(vista.callback(|_| Messaggio::ChiudiErrore))
                .grid_row(1)
                .into(),
            None => View::empty(),
        };
        let barra: View = if self.intero {
            View::empty()
        } else {
            self.barra(vista)
        };
        let contenuto = if self.pagine.is_empty() || self.impagino {
            self.accoglienza(vista)
        } else {
            self.documento()
        };

        Border::new()
            .background(SFONDO)
            .drop_policy(
                DragDropPolicy::new().storage_items(DragDropAction::new(DragDropOperation::Copy)),
            )
            .on_drop(vista.callback(Messaggio::Rilasciato))
            .content(
                Grid::new()
                    .rows([GridLength::STAR, GridLength::Auto, GridLength::Auto])
                    .children((contenuto, errore, barra)),
            )
    }
}

pub fn avvia() {
    if rustbox::impostazioni::una_copia(&rustbox::impostazioni::Ini::di("portolano", "Portolano")) {
        let file: Vec<String> = std::env::args_os()
            .skip(1)
            .take(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        if rustbox::unica::passata_a_quella_aperta("portolano", &file) {
            return;
        }
    }
    if let Err(e) = App::run_component::<Portolano>(()) {
        eprintln!("Impossibile aprire la finestra: {e}");
    }
}
