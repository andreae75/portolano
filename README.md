# Portolano

Visualizzatore di documenti Markdown, impaginati come un libro: pagine A4 con margini,
testo giustificato e sillabato, tabelle e codice, una sotto l'altra come in un lettore PDF.
L'impaginazione la fa [Typst](https://typst.app), dentro il programma: niente da installare.

Fa parte di **Rustbox**, una raccolta di programmini in Rust: [Pescatore](https://github.com/andreae75/pescatore) (scarica gallerie), [Retino](https://github.com/andreae75/retino) (legge i fumetti), [Ferry](https://github.com/andreae75/ferry) (copia e sposta file) e [Rustabile](https://github.com/andreae75/rustabile) (musica).

Come gli altri: una parte comune (`nucleo/`, Typst e i testi in sei lingue) e una finestra per
sistema: Windows (`winui/`, WinUI 3) e Mac (`macos/`, AppKit nativo, con le pagine mostrate da
PDFKit come in Anteprima). Quella GTK4 per Linux è da fare.

## Comandi

| Cosa | Come |
|---|---|
| Aprire | Trascinare il file sulla finestra, Ctrl+O, o «Apri con» |
| Scorrere | Rotella, barre di scorrimento, PagSu/PagGiù |
| Ingrandire / rimpicciolire | Ctrl+rotella, Ctrl+ e Ctrl−; Ctrl+0 torna alla larghezza della finestra |
| Rileggere il file dopo averlo modificato | F5 |
| Schermo intero | F11 o Alt+Invio; Esc per uscire |

Sul Mac i comandi sono nei menu, con i tasti soliti: ⌘O apre, ⌘R ricarica, ⌘+ e ⌘− ingrandiscono e
rimpiccioliscono (anche col pinch sul trackpad), ⌘0 torna alla larghezza della finestra, ⌃⌘F
schermo intero. Il testo si seleziona e si copia, i collegamenti si aprono col clic.

## Lingue

Italiano, inglese, tedesco, spagnolo, francese e portoghese, scelta da quella del sistema
(su Windows prima quella regionale). Per provarne un'altra: variabile `PORTOLANO_LINGUA=de`.

## Installazione

`cargo build --release -p portolano-winui` produce un solo `Portolano.exe`, che usa il
Windows App Runtime 2 già installato; va con gli altri in `C:\Bin\Rustbox`.

Sul Mac `macos/crea-app.sh` compila e crea `Portolano.app` (con icona e firma locale) e la mette
con gli altri in `~/Applications/Rustbox`; da lì il Finder la propone in «Apri con» per i file `.md`.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
