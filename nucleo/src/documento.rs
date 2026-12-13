use std::path::Path;

use anyhow::{Context, Result, anyhow};
use markdown_to_typst::bundled::font_store;
use markdown_to_typst::convert::{ConvertOptions, markdown_to_typst};
use rustbox::impostazioni::Ini;
use typst::diag::Warned;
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
        let typst = markdown_to_typst(markdown, &mut opzioni).typst;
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
}
