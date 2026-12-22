use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use markdown_to_typst::bundled::font_store;
use markdown_to_typst::convert::{ConvertOptions, markdown_to_typst};
use pulldown_cmark::{Event, Options, Parser, Tag};
use rustbox::impostazioni::Ini;
use typst::diag::Warned;
use typst::foundations::{NativeElement, StyleChain};
use typst::introspection::Introspector;
use typst::layout::{Frame, FrameItem, Point};
use typst::model::{Destination, HeadingElem};
use typst::utils::Scalar;
use typst_as_lib::TypstEngine;
use typst_layout::PagedDocument;

/// La pagina: il formato scelto in Plancia (A4 se non c'è), i margini di un libro, testo giustificato.
const IMPAGINAZIONE: &str = r##"#set page(paper: "FORMATO", margin: (x: 2.4cm, y: 2.6cm), numbering: "1")
#set text(size: 11pt, lang: "LINGUA")
#set par(justify: true, leading: 0.7em)
#show heading: set block(above: 1.4em, below: 0.8em)
#show raw.where(block: true): block.with(fill: luma(245), inset: 8pt, radius: 3pt, width: 100%)
#show link: set text(fill: rgb("#b7410e"))
"##;

/// I collegamenti che un PDF non saprebbe seguire (`#titolo`, `altro.md`) passano da Typst
/// sotto questo indirizzo finto, per ritrovare il rettangolo dove sono finiti.
const INTERNO: &str = "https://portolano.invalid/?";

/// Un titolo per l'indice; `y` in punti dall'alto della pagina.
#[derive(Clone, Debug)]
pub struct Titolo {
    pub testo: String,
    pub livello: usize,
    pub pagina: usize,
    pub y: f64,
}

/// Il rettangolo di un collegamento, in punti dentro la pagina.
#[derive(Clone, Debug)]
pub struct Collegamento {
    pub pagina: usize,
    pub x: f64,
    pub y: f64,
    pub larga: f64,
    pub alta: f64,
    /// Come scritto nel Markdown.
    pub dove: String,
}

/// Un documento Markdown impaginato.
pub struct Documento {
    pagine: PagedDocument,
}

impl Documento {
    /// Legge e impagina il file. Le immagini si cercano accanto al file.
    pub fn apri(percorso: &Path) -> Result<Self> {
        let testo =
            std::fs::read_to_string(percorso).with_context(|| format!("{}", percorso.display()))?;
        let cartella = percorso.parent().unwrap_or(Path::new("."));
        Self::impagina(&testo, cartella)
    }

    pub fn impagina(markdown: &str, cartella: &Path) -> Result<Self> {
        let mut opzioni = ConvertOptions::new(cartella);
        let typst = markdown_to_typst(&segna_interni(markdown), &mut opzioni).typst;
        let lingua = crate::lingua::lingua().codice();
        // Solo i formati che Plancia offre: un valore strano nel file non arriva a Typst.
        let formato = match Ini::di("portolano", "Portolano").leggi("pagina") {
            Some(f @ ("a4" | "a5" | "us-letter")) => f.to_string(),
            _ => "a4".into(),
        };
        let sorgente = IMPAGINAZIONE
            .replace("LINGUA", lingua)
            .replace("FORMATO", &formato)
            + &typst;
        let motore = TypstEngine::builder()
            .main_file(("/portolano.typ", sorgente))
            .fonts(font_store().fonts().iter().cloned())
            .with_file_system_resolver(cartella)
            .build();
        let Warned { output, .. } = motore.compile::<PagedDocument>();
        let pagine = output.map_err(|e| anyhow!("{e:?}"))?;
        Ok(Self { pagine })
    }

    /// I titoli, nell'ordine del documento.
    pub fn titoli(&self) -> Vec<Titolo> {
        let introspezione = self.pagine.introspector();
        introspezione
            .query(&HeadingElem::ELEM.select())
            .iter()
            .filter_map(|contenuto| {
                let titolo = contenuto.to_packed::<HeadingElem>()?;
                let posto = introspezione.position(contenuto.location()?)?;
                Some(Titolo {
                    testo: titolo.body.plain_text().to_string(),
                    livello: titolo.resolve_level(StyleChain::default()).get(),
                    pagina: posto.page.get() - 1,
                    y: posto.point.y.to_pt(),
                })
            })
            .collect()
    }

    pub fn collegamenti(&self) -> Vec<Collegamento> {
        let mut trovati = Vec::new();
        for (pagina, p) in self.pagine.pages().iter().enumerate() {
            raccogli(&p.frame, Point::zero(), pagina, &mut trovati);
        }
        trovati
    }

    pub fn quante(&self) -> usize {
        self.pagine.pages().len()
    }

    /// Larghezza e altezza della pagina in punti tipografici.
    pub fn misure(&self, pagina: usize) -> (f64, f64) {
        let m = self.pagine.pages()[pagina].frame.size();
        (m.x.to_pt(), m.y.to_pt())
    }

    /// La pagina come PNG, con `pixel_per_punto` pixel per ogni punto tipografico.
    pub fn immagine(&self, pagina: usize, pixel_per_punto: f32) -> Vec<u8> {
        let opzioni = typst_render::RenderOptions {
            pixel_per_pt: Scalar::new(pixel_per_punto.into()),
            ..Default::default()
        };
        typst_render::render(&self.pagine.pages()[pagina], &opzioni)
            .encode_png()
            .unwrap_or_default()
    }
}

/// Il nome con cui un `#collegamento` chiama un titolo, come su GitHub.
pub fn ancora(titolo: &str) -> String {
    titolo
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c => c.is_alphanumeric().then_some(c),
        })
        .collect()
}

/// L'indice del titolo chiamato da `nome`; i doppioni prendono `-1`, `-2`…
pub fn cerca_ancora(titoli: &[Titolo], nome: &str) -> Option<usize> {
    let nome = nome.to_lowercase();
    let mut visti = HashMap::new();
    titoli.iter().position(|t| {
        let base = ancora(&t.testo);
        let n = visti.entry(base.clone()).or_insert(0);
        let questo = if *n == 0 {
            base
        } else {
            format!("{base}-{n}")
        };
        *n += 1;
        questo == nome
    })
}

/// `%C3%A8` → `è`.
pub fn decodifica(testo: &str) -> String {
    let mut byte = Vec::with_capacity(testo.len());
    let mut resto = testo.as_bytes();
    while let Some((&b, dopo)) = resto.split_first() {
        let esadecimale = dopo
            .get(..2)
            .filter(|_| b == b'%')
            .and_then(|c| std::str::from_utf8(c).ok())
            .and_then(|c| u8::from_str_radix(c, 16).ok());
        match esadecimale {
            Some(v) => {
                byte.push(v);
                resto = &dopo[2..];
            }
            None => {
                byte.push(b);
                resto = dopo;
            }
        }
    }
    String::from_utf8_lossy(&byte).into_owned()
}

fn codifica(testo: &str) -> String {
    testo
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Riscrive le destinazioni relative dei collegamenti sotto `INTERNO`.
fn segna_interni(markdown: &str) -> String {
    let mut cambi = Vec::new();
    for (evento, dove) in Parser::new_ext(markdown, Options::all()).into_offset_iter() {
        let Event::Start(Tag::Link { dest_url, .. }) = evento else {
            continue;
        };
        // Con uno schema (`https:`, `mailto:`…) resta com'è.
        if dest_url.is_empty() || dest_url.contains(':') {
            continue;
        }
        // Nei collegamenti «per riferimento» la destinazione sta altrove: restano testo.
        if let Some(i) = markdown[dove.clone()].rfind(dest_url.as_ref()) {
            let inizio = dove.start + i;
            cambi.push((inizio..inizio + dest_url.len(), codifica(&dest_url)));
        }
    }
    cambi.sort_by_key(|(tratto, _)| tratto.start);
    let mut nuovo = markdown.to_string();
    for (tratto, destinazione) in cambi.into_iter().rev() {
        nuovo.replace_range(tratto, &format!("{INTERNO}{destinazione}"));
    }
    nuovo
}

fn raccogli(frame: &Frame, origine: Point, pagina: usize, trovati: &mut Vec<Collegamento>) {
    for (posto, cosa) in frame.items() {
        let posto = origine + *posto;
        match cosa {
            FrameItem::Group(gruppo) => raccogli(&gruppo.frame, posto, pagina, trovati),
            FrameItem::Link(Destination::Url(url), misura) => {
                let dove = match url.as_str().strip_prefix(INTERNO) {
                    Some(interno) => decodifica(interno),
                    None => url.as_str().to_string(),
                };
                trovati.push(Collegamento {
                    pagina,
                    x: posto.x.to_pt(),
                    y: posto.y.to_pt(),
                    larga: misura.x.to_pt(),
                    alta: misura.y.to_pt(),
                    dove,
                });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn impagina_un_markdown() {
        let md = "# Titolo\n\nUn *paragrafo* con `codice`.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n";
        let d = Documento::impagina(md, Path::new(".")).unwrap();
        assert_eq!(d.quante(), 1);
        let (larga, alta) = d.misure(0);
        assert!((larga - 595.3).abs() < 1.0 && (alta - 841.9).abs() < 1.0);
        assert!(d.immagine(0, 1.0).starts_with(b"\x89PNG"));
    }

    #[test]
    fn titoli_e_collegamenti() {
        let md = "# Uno\n\n[giù](#perch%C3%A9-no) e [altro](altro.md) e [web](https://example.com)\n\n## Perché no\n";
        let d = Documento::impagina(md, Path::new(".")).unwrap();
        let titoli = d.titoli();
        assert_eq!(titoli.len(), 2);
        assert_eq!(titoli[1].livello, titoli[0].livello + 1);
        let dove: Vec<_> = d.collegamenti().into_iter().map(|c| c.dove).collect();
        assert_eq!(dove.len(), 3, "{dove:?}");
        assert_eq!(dove[1], "altro.md");
        let nome = decodifica(dove[0].trim_start_matches('#'));
        assert_eq!(cerca_ancora(&titoli, &nome), Some(1));
    }
}
