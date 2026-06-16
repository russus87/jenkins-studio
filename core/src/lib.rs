//! # jenkins-studio-core
//!
//! Tutta la logica di Jenkins Studio, in Rust puro (niente Tauri, niente rete).
//!
//! - [`pipeline`]  parser dei Jenkinsfile declarative -> grafo di stage
//! - [`cron`]      motore cron in sintassi Jenkins (simbolo `H`, range, step, alias)
//! - [`triggers`]  estrazione e classificazione dei trigger di una pipeline
//! - [`diff`]      diff strutturale tra due pipeline
//! - [`history`]   simulatore deterministico di build history e artifact
//! - [`samples`]   alcuni Jenkinsfile d'esempio incorporati nel binario

pub mod cron;
pub mod diff;
pub mod history;
pub mod model;
pub mod pipeline;
pub mod samples;
pub mod triggers;

pub use model::*;

/// Errori della libreria.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("errore di I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("Jenkinsfile non valido: {0}")]
    Parse(String),
    #[error("espressione cron non valida: {0}")]
    Cron(String),
}

/// Alias comodo.
pub type Result<T> = std::result::Result<T, Error>;

/// Hash deterministico (FNV-1a a 64 bit) usato un po' ovunque: per risolvere il
/// simbolo `H` dei cron come fa Jenkins (valore stabile per espressione) e per
/// seminare il simulatore di build. Stesso input -> stesso output, sempre.
pub fn fnv1a(seed: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in seed.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
