# Portolano

Visualizzatore di documenti Markdown, impaginati come un libro: pagine A4 con margini,
testo giustificato e sillabato, tabelle e codice, una sotto l'altra come in un lettore PDF.
L'impaginazione la fa [Typst](https://typst.app), dentro il programma: niente da installare.

Fa parte di **Rustbox**, una raccolta di programmini in Rust: [Pescatore](https://github.com/andreae75/pescatore) (scarica gallerie), [Retino](https://github.com/andreae75/retino) (legge i fumetti), [Ferry](https://github.com/andreae75/ferry) (copia e sposta file) e [Rustabile](https://github.com/andreae75/rustabile) (musica).

Come gli altri: una parte comune (`nucleo/`, Typst e i testi in sei lingue) e una finestra per
sistema. C'è quella per Windows (`winui/`, WinUI 3); quella GTK4 per Linux e Mac è da fare.

## Comandi

| Cosa | Come |
|---|---|
| Aprire | Trascinare il file sulla finestra, Ctrl+O, o «Apri con» |
| Scorrere | Rotella, barre di scorrimento, PagSu/PagGiù |
| Saltare a un capitolo | Clic sul titolo nell'indice a sinistra; Ctrl+B lo mostra o nasconde |
| Seguire un collegamento | Clic: le parti del documento e gli altri `.md` si aprono qui, i siti nel browser |
| Tornare indietro / avanti | Alt+← e Alt+→, i tasti laterali del mouse, o le frecce nella barra |
| Ingrandire / rimpicciolire | Ctrl+rotella, Ctrl+ e Ctrl−; Ctrl+0 torna alla larghezza della finestra |
| Rileggere il file dopo averlo modificato | F5 |
| Schermo intero | F11 o Alt+Invio; Esc per uscire |

## Lingue

Italiano, inglese, tedesco, spagnolo, francese e portoghese: quella scelta in Plancia, o quella
del sistema (su Windows prima quella regionale). Per provarne un'altra: variabile `RUSTBOX_LINGUA=de`.

## Impostazioni

Stanno in Plancia, il pannello di Rustbox: l'icona con l'ingranaggio in basso a destra la apre
alla pagina di Portolano. Formato della pagina (A4, Lettera, A5) e «solo una copia aperta».

## Installazione

`cargo build --release -p portolano-winui` produce un solo `Portolano.exe`, che usa il
Windows App Runtime 2 già installato; va con gli altri in `C:\Bin\Rustbox`.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
