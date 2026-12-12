//! Mette l'icona dentro il programma. `portolano.ico` è ricavata da `data/portolano.svg` (16–256 pixel).

fn main() {
    println!("cargo:rerun-if-changed=portolano.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut risorse = winresource::WindowsResource::new();
    risorse.set_icon("portolano.ico");
    // Il nome che Windows mostra in "Apri con" e in Gestione attività.
    risorse.set("FileDescription", "Portolano");
    risorse.set("ProductName", "Portolano");
    risorse
        .compile()
        .expect("impossibile aggiungere l'icona al programma");
}
