//! Dove è arrivato lo scorrimento del documento, e come portarlo altrove. windows-reactor non lo
//! offre: lo chiediamo a UI Automation, da un thread suo (quello della finestra deve rispondere).

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationScrollPattern, TreeScope_Descendants,
    UIA_ScrollPatternId,
};

use crate::sistema::{self, Comando};

/// Porta lo scorrimento a `dove` punti dall'inizio di un contenuto alto `alto`.
pub struct Vai {
    pub dove: f64,
    pub alto: f64,
}

/// Controlla ogni 200 ms la finestra `h` e manda `Comando::Posizione` quando qualcosa cambia.
pub fn avvia(h: isize) -> mpsc::Sender<Vai> {
    let (tx, rx) = mpsc::channel::<Vai>();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(uia) = CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        else {
            return;
        };
        let mut da_fare: Option<(Vai, u32)> = None;
        let mut ultima = None;
        loop {
            match rx.recv_timeout(Duration::from_millis(200)) {
                // Un attimo perché la finestra disegni quello che ha appena cambiato.
                Ok(vai) => {
                    da_fare = Some((vai, 10));
                    std::thread::sleep(Duration::from_millis(80));
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            let Some(pagine) = documento(&uia, HWND(h as *mut _)) else {
                // Il documento può non essere ancora disegnato: si riprova qualche volta.
                da_fare = da_fare.and_then(|(v, n)| (n > 0).then(|| (v, n - 1)));
                ultima = None;
                continue;
            };
            let (Ok(mut percento), Ok(vista)) = (
                pagine.CurrentVerticalScrollPercent(),
                pagine.CurrentVerticalViewSize(),
            ) else {
                continue;
            };
            if let Some((vai, _)) = da_fare.take() {
                let visibile = vai.alto * vista / 100.0;
                if vai.alto > visibile {
                    percento = (vai.dove / (vai.alto - visibile) * 100.0).clamp(0.0, 100.0);
                    // -1: lo scorrimento orizzontale resta com'è.
                    let _ = pagine.SetScrollPercent(-1.0, percento);
                }
            }
            if ultima != Some((percento, vista)) {
                ultima = Some((percento, vista));
                sistema::invia(Comando::Posizione { percento, vista });
            }
        }
    });
    tx
}

/// Il riquadro che scorre più largo: le pagine (l'altro è l'indice).
unsafe fn documento(uia: &IUIAutomation, h: HWND) -> Option<IUIAutomationScrollPattern> {
    unsafe {
        let finestra = uia.ElementFromHandle(h).ok()?;
        let tutti = finestra
            .FindAll(TreeScope_Descendants, &uia.ControlViewCondition().ok()?)
            .ok()?;
        (0..tutti.Length().ok()?)
            .filter_map(|i| {
                let e = tutti.GetElement(i).ok()?;
                let scorre: IUIAutomationScrollPattern =
                    e.GetCurrentPatternAs(UIA_ScrollPatternId).ok()?;
                if !scorre.CurrentVerticallyScrollable().ok()?.as_bool() {
                    return None;
                }
                let r = e.CurrentBoundingRectangle().ok()?;
                Some((r.right - r.left, scorre))
            })
            .max_by_key(|(larga, _)| *larga)
            // L'indice è stretto: se scorre solo lui, le pagine stanno già tutte nella finestra.
            .filter(|(larga, _)| *larga > 400)
            .map(|(_, scorre)| scorre)
    }
}
