//! Jenkinsfile d'esempio incorporati nel binario.
//!
//! Servono a far trovare l'app "viva" al primo avvio, senza dover collegare un
//! server Jenkins ne' avere file sul disco. `web-app` e `web-app-v2` sono due
//! versioni della stessa pipeline: ottime per provare il diff.

/// Un esempio: nome leggibile + contenuto del Jenkinsfile.
pub struct Sample {
    pub name: &'static str,
    pub source: &'static str,
}

/// Tutti gli esempi disponibili.
pub fn all() -> Vec<Sample> {
    vec![
        Sample {
            name: "web-app",
            source: include_str!("../samples/web-app.Jenkinsfile"),
        },
        Sample {
            name: "web-app-v2",
            source: include_str!("../samples/web-app-v2.Jenkinsfile"),
        },
        Sample {
            name: "rust-service",
            source: include_str!("../samples/rust-service.Jenkinsfile"),
        },
        Sample {
            name: "nightly-batch",
            source: include_str!("../samples/nightly-batch.Jenkinsfile"),
        },
    ]
}
