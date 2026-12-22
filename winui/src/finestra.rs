//! La finestra: le pagine una sotto l'altra su fondo scuro, come in un lettore PDF;
//! i comandi in una barra in fondo. La rotella scorre, Ctrl+rotella ingrandisce.
//! A sinistra l'indice dei titoli; i collegamenti si cliccano, con indietro e avanti.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use portolano_nucleo::lingua::n_pagine;
use portolano_nucleo::{
    Collegamento, Documento, Testo, Titolo, cerca_ancora, decodifica, t,
};
use windows_reactor::*;

use crate::scorri::{self, Vai};
use crate::sistema::{self, Comando};

const SFONDO: Color = Color::argb(255, 40, 40, 40);
/// Pixel per punto tipografico: 2,5 = 180 dpi, nitido anche ingrandito di un po'.
const NITIDEZZA: f32 = 2.5;
/// Le pagine non si allargano oltre questa misura a zoom 100%, anche a finestra grande.
const LARGHEZZA_MASSIMA: f64 = 900.0;
const LARGHEZZA_INDICE: f64 = 260.0;
/// Il bordo intorno alle pagine e lo spazio tra una e l'altra.
const BORDO: f64 = 24.0;
const SPAZIO: f64 = 16.0;

/// Una pagina pronta da mostrare.
#[derive(Clone)]
struct Pagina {
    immagine: EncodedImage,
    /// In punti tipografici.
    larga: f64,
    alta: f64,
}

/// Un posto nel documento, che resta lo stesso cambiando ingrandimento: `y` in punti.
#[derive(Clone, Copy, Default)]
struct Punto {
    pagina: usize,
    y: f64,
}

/// Dove andare appena il documento è impaginato.
enum Arrivo {
    Punto(Punto),
    Ancora(String),
}

#[derive(Clone)]
struct Impaginato {
    pagine: Vec<Pagina>,
    titoli: Vec<Titolo>,
    collegamenti: Vec<Collegamento>,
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
    Impaginato(Result<Impaginato, String>),
    /// Un titolo dell'indice.
    Titolo(usize),
    /// Un collegamento cliccato nella pagina.
    Segui(String),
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
    titoli: Vec<Titolo>,
    collegamenti: Vec<Collegamento>,
    indice: bool,
    /// Lo scorrimento: percentuale e parte visibile, come li dice `scorri`.
    percento: f64,
    vista_percento: f64,
    indietro: Vec<(PathBuf, Punto)>,
    avanti: Vec<(PathBuf, Punto)>,
    arrivo: Option<Arrivo>,
    scorri: Option<mpsc::Sender<Vai>>,
}

impl Portolano {
    /// Impagina su un altro thread: un documento lungo richiede qualche secondo.
    fn apri(&mut self, percorso: PathBuf, contesto: &ComponentContext<Self>) {
        self.percorso = Some(percorso.clone());
        self.impagino = true;
        self.errore = None;
        contesto.spawn_background(move |_| Messaggio::Impaginato(impagina(&percorso)));
    }

    /// Va a un altro documento (o a un altro punto), ricordando da dove si viene.
    fn vai_a(&mut self, percorso: PathBuf, arrivo: Arrivo, contesto: &ComponentContext<Self>) {
        self.ricorda();
        self.arrivo = Some(arrivo);
        self.apri(percorso, contesto);
    }

    fn ricorda(&mut self) {
        if let Some(qui) = self.qui() {
            self.indietro.push(qui);
            self.avanti.clear();
        }
    }

    fn qui(&self) -> Option<(PathBuf, Punto)> {
        if self.pagine.is_empty() {
            return None;
        }
        Some((self.percorso.clone()?, self.punto(self.posizione())))
    }

    /// Indietro (`true`) o avanti nella cronologia.
    fn torna(&mut self, indietro: bool, contesto: &ComponentContext<Self>) {
        let da = if indietro {
            &mut self.indietro
        } else {
            &mut self.avanti
        };
        let Some((percorso, punto)) = da.pop() else {
            return;
        };
        if let Some(qui) = self.qui() {
            if indietro {
                self.avanti.push(qui);
            } else {
                self.indietro.push(qui);
            }
        }
        if self.percorso.as_ref() == Some(&percorso) {
            self.scorri_a(punto);
        } else {
            self.arrivo = Some(Arrivo::Punto(punto));
            self.apri(percorso, contesto);
        }
    }

    fn segui(&mut self, dove: &str, contesto: &ComponentContext<Self>) {
        let piccolo = dove.to_ascii_lowercase();
        if ["http://", "https://", "mailto:"]
            .iter()
            .any(|s| piccolo.starts_with(s))
        {
            sistema::apri_indirizzo(dove);
            return;
        }
        if dove.contains(':') {
            return;
        }
        let (file, ancora) = dove.split_once('#').unwrap_or((dove, ""));
        let (file, ancora) = (decodifica(file), decodifica(ancora));
        if file.is_empty() {
            if let Some(i) = cerca_ancora(&self.titoli, &ancora) {
                self.ricorda();
                self.al_titolo(i);
            }
            return;
        }
        // Solo documenti: un collegamento non deve poter avviare un programma.
        let file = Path::new(&file);
        let documento = file.extension().is_some_and(|e| {
            ["md", "markdown", "txt"]
                .iter()
                .any(|buona| e.eq_ignore_ascii_case(buona))
        });
        let cartella = self.percorso.as_deref().and_then(Path::parent);
        if let Some(cartella) = cartella.filter(|_| documento) {
            let arrivo = if ancora.is_empty() {
                Arrivo::Punto(Punto::default())
            } else {
                Arrivo::Ancora(ancora)
            };
            self.vai_a(cartella.join(file), arrivo, contesto);
        }
    }

    fn al_titolo(&mut self, i: usize) {
        if let Some(t) = self.titoli.get(i) {
            // Un filo di margine sopra il titolo.
            self.scorri_a(Punto {
                pagina: t.pagina,
                y: (t.y - 12.0).max(0.0),
            });
        }
    }

    /// Pixel per punto tipografico, all'ingrandimento di ora.
    fn scala(&self) -> f64 {
        // A zoom 100% la pagina più larga riempie lo spazio, lasciando un margine.
        let larga = self.pagine.iter().map(|p| p.larga).fold(1.0, f64::max);
        let indice = if self.con_indice() {
            LARGHEZZA_INDICE
        } else {
            0.0
        };
        let spazio = (self.area.0 - indice - 2.0 * BORDO).clamp(200.0, LARGHEZZA_MASSIMA);
        spazio / larga * self.zoom
    }

    fn con_indice(&self) -> bool {
        self.indice && !self.titoli.is_empty()
    }

    /// Dove comincia un punto, in pixel dall'inizio di tutto il documento.
    fn altezza(&self, punto: Punto) -> f64 {
        let scala = self.scala();
        let prima: f64 = self
            .pagine
            .iter()
            .take(punto.pagina)
            .map(|p| p.alta * scala + SPAZIO)
            .sum();
        BORDO + prima + punto.y * scala
    }

    fn alto_tutto(&self) -> f64 {
        self.altezza(Punto {
            pagina: self.pagine.len(),
            y: 0.0,
        }) - SPAZIO
            + BORDO
    }

    /// Il contrario di `altezza`.
    fn punto(&self, mut altezza: f64) -> Punto {
        let scala = self.scala();
        altezza = (altezza - BORDO).max(0.0);
        for (pagina, p) in self.pagine.iter().enumerate() {
            let passo = p.alta * scala + SPAZIO;
            if altezza < passo {
                return Punto {
                    pagina,
                    y: altezza / scala,
                };
            }
            altezza -= passo;
        }
        Punto::default()
    }

    /// Lo scorrimento di ora, in pixel.
    fn posizione(&self) -> f64 {
        let visibile = self.alto_tutto() * self.vista_percento / 100.0;
        (self.alto_tutto() - visibile).max(0.0) * self.percento.max(0.0) / 100.0
    }

    fn scorri_a(&mut self, punto: Punto) {
        let alto = self.alto_tutto();
        let dove = self.altezza(punto).min(alto);
        // Il bordo sopra la prima pagina si rivede tornando in cima.
        let dove = if dove <= BORDO { 0.0 } else { dove };
        if let Some(tx) = &self.scorri {
            let _ = tx.send(Vai { dove, alto });
        }
    }

    /// L'ultimo titolo passato sopra la cima della finestra.
    fn titolo_attivo(&self) -> usize {
        let cima = self.posizione() + 60.0;
        self.titoli
            .iter()
            .rposition(|t| {
                self.altezza(Punto {
                    pagina: t.pagina,
                    y: t.y,
                }) <= cima
            })
            .unwrap_or(0)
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
                    // Si resta dove si era.
                    self.arrivo = self.qui().map(|(_, punto)| Arrivo::Punto(punto));
                    self.apri(p, contesto);
                }
            }
            Comando::Rilasciato(percorso) => {
                self.vai_a(percorso, Arrivo::Punto(Punto::default()), contesto);
            }
            Comando::ZoomPiu => self.zooma(self.zoom * 1.25),
            Comando::ZoomMeno => self.zooma(self.zoom / 1.25),
            Comando::ZoomVia => self.zooma(1.0),
            Comando::Indietro => self.torna(true, contesto),
            Comando::Avanti => self.torna(false, contesto),
            Comando::Indice => {
                self.indice = !self.indice;
                self.zooma(self.zoom);
            }
            Comando::Posizione { percento, vista } => {
                self.percento = percento;
                self.vista_percento = vista;
            }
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

    fn documento(&self, vista: &mut ViewContext<Self>) -> View {
        let scala = self.scala();
        let mut pagine = Vec::with_capacity(self.pagine.len());
        for (i, p) in self.pagine.iter().enumerate() {
            let foglio: View = Image::new()
                .source_data(p.immagine.clone())
                .stretch(Stretch::Fill)
                .width(p.larga * scala)
                .height(p.alta * scala)
                .into();
            // Sopra l'immagine, un pulsante trasparente per ogni collegamento.
            let mut strati = vec![(0u64, foglio)];
            for (n, c) in self.collegamenti.iter().enumerate() {
                if c.pagina != i {
                    continue;
                }
                let dove = c.dove.clone();
                let pulsante = HyperlinkButton::new()
                    .on_click(vista.message(Messaggio::Segui(c.dove.clone())))
                    .horizontal_alignment(HorizontalAlignment::Left)
                    .vertical_alignment(VerticalAlignment::Top)
                    .margin(Thickness::new(c.x * scala, c.y * scala, 0.0, 0.0))
                    .min_width(0.0)
                    .min_height(0.0)
                    .width(c.larga * scala)
                    .height(c.alta * scala)
                    .content("")
                    .tooltip(dove);
                strati.push((n as u64 + 1, pulsante));
            }
            let pagina: View = Border::new()
                .background(Color::argb(255, 255, 255, 255))
                .horizontal_alignment(HorizontalAlignment::Center)
                .content(
                    Grid::new()
                        .width(p.larga * scala)
                        .height(p.alta * scala)
                        .keyed_children(strati),
                )
                .into();
            pagine.push((i as u64, pagina));
        }
        ScrollViewer::new()
            .horizontal_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .grid_column(1)
            .content(
                StackPanel::new()
                    .spacing(SPAZIO)
                    .margin(Thickness::new(BORDO, BORDO, BORDO, BORDO))
                    .keyed_children(pagine),
            )
            .into()
    }

    fn colonna_indice(&self, vista: &mut ViewContext<Self>) -> View {
        let attivo = self.titolo_attivo();
        let primo = self.titoli.iter().map(|t| t.livello).min().unwrap_or(1);
        let voci = self.titoli.iter().enumerate().map(|(i, titolo)| {
            let rientro = (titolo.livello - primo).min(4) as f64 * 14.0;
            let larga = LARGHEZZA_INDICE - 24.0 - rientro;
            let voce: View = Button::new()
                .style(if i == attivo {
                    ButtonStyle::Default
                } else {
                    ButtonStyle::Subtle
                })
                .on_click(vista.message(Messaggio::Titolo(i)))
                .margin(Thickness::new(rientro, 0.0, 0.0, 0.0))
                .horizontal_alignment(HorizontalAlignment::Left)
                .width(larga)
                .content(
                    TextBlock::new()
                        .text(titolo.testo.clone())
                        .width(larga - 24.0)
                        .max_lines(1)
                        .text_trimming(TextTrimming::CharacterEllipsis),
                )
                .tooltip(titolo.testo.clone());
            (i as u64, voce)
        });
        Border::new()
            .width(LARGHEZZA_INDICE)
            .background(ThemeBrush::SolidBackground)
            .content(
                ScrollViewer::new()
                    .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                    .content(
                        StackPanel::new()
                            .spacing(2.0)
                            .margin(Thickness::new(8.0, 8.0, 16.0, 8.0))
                            .keyed_children(voci),
                    ),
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
                                    Symbol::List,
                                    t(Testo::Indice),
                                    cmd(Comando::Indice),
                                ),
                                Self::pulsante(
                                    Symbol::Back,
                                    t(Testo::Indietro),
                                    cmd(Comando::Indietro),
                                ),
                                Self::pulsante(
                                    Symbol::Forward,
                                    t(Testo::Avanti),
                                    cmd(Comando::Avanti),
                                ),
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
fn impagina(percorso: &Path) -> Result<Impaginato, String> {
    let documento = Documento::apri(percorso).map_err(|e| format!("{e:#}"))?;
    let pagine = (0..documento.quante())
        .map(|i| {
            let (larga, alta) = documento.misure(i);
            Pagina {
                immagine: EncodedImage::new(documento.immagine(i, NITIDEZZA)),
                larga,
                alta,
            }
        })
        .collect();
    Ok(Impaginato {
        pagine,
        titoli: documento.titoli(),
        collegamenti: documento.collegamenti(),
    })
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
            titoli: Vec::new(),
            collegamenti: Vec::new(),
            indice: true,
            percento: 0.0,
            vista_percento: 100.0,
            indietro: Vec::new(),
            avanti: Vec::new(),
            arrivo: None,
            scorri: None,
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
                self.scorri = sistema::finestra().map(|h| scorri::avvia(h.0 as isize));
                self.zooma(self.zoom);
            }
            Messaggio::Apri => Self::scegli(contesto),
            Messaggio::Scelto(Some(p)) => {
                self.vai_a(p, Arrivo::Punto(Punto::default()), contesto);
            }
            Messaggio::Scelto(None) => {}
            Messaggio::Rilasciato(DroppedData::StorageItems(file)) => {
                if let Some(f) = file.into_iter().next() {
                    let inizio = Arrivo::Punto(Punto::default());
                    self.vai_a(f.path.into(), inizio, contesto);
                }
            }
            Messaggio::Rilasciato(_) => {}
            Messaggio::Impaginato(risultato) => {
                self.impagino = false;
                self.zooma(self.zoom);
                match risultato {
                    Ok(fatto) => {
                        self.pagine = fatto.pagine;
                        self.titoli = fatto.titoli;
                        self.collegamenti = fatto.collegamenti;
                        self.percento = 0.0;
                        match self.arrivo.take() {
                            Some(Arrivo::Punto(punto)) => self.scorri_a(punto),
                            Some(Arrivo::Ancora(nome)) => {
                                if let Some(i) = cerca_ancora(&self.titoli, &nome) {
                                    self.al_titolo(i);
                                }
                            }
                            None => {}
                        }
                    }
                    Err(e) => {
                        // Resta il documento di prima: il nome nella barra non deve cambiare.
                        self.errore = Some(e);
                        self.arrivo = None;
                        self.pagine.clear();
                        self.titoli.clear();
                        self.collegamenti.clear();
                    }
                }
            }
            Messaggio::ChiudiErrore => self.errore = None,
            Messaggio::Titolo(i) => {
                self.ricorda();
                self.al_titolo(i);
            }
            Messaggio::Segui(dove) => self.segui(&dove, contesto),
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
            let indice = if self.con_indice() {
                self.colonna_indice(vista)
            } else {
                View::empty()
            };
            Grid::new()
                .columns([GridLength::Auto, GridLength::STAR])
                .children((indice, self.documento(vista)))
                .into()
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
