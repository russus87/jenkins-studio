//! Strutture dati condivise con la UI (serializzate in JSON da Tauri).

use serde::{Deserialize, Serialize};

/// Tipo di trigger di una pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TriggerKind {
    /// `cron('...')`: pianificazione a tempo.
    Cron,
    /// `pollSCM('...')`: polling periodico del repository.
    PollScm,
    /// `upstream(...)`: parte dopo un altro job.
    Upstream,
    /// `githubPush()` / hook SCM: parte a ogni push.
    ScmPush,
    /// Qualsiasi altro trigger non riconosciuto.
    Other,
}

/// Un trigger estratto da una pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trigger {
    pub kind: TriggerKind,
    /// L'argomento principale (l'espressione cron, lo spec SCM, il nome upstream).
    pub expr: String,
    /// La riga originale cosi' com'era scritta nel Jenkinsfile.
    pub raw: String,
}

/// Uno stage della pipeline. Puo' contenere rami `parallel` annidati.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    /// Riassunti dei passi (`sh '…'`, `echo '…'`, …).
    pub steps: Vec<String>,
    /// Condizione `when { … }` se presente (testo grezzo, una riga).
    pub when: Option<String>,
    /// `agent` specifico dello stage, se diverso da quello globale.
    pub agent: Option<String>,
    /// Rami in parallelo: ogni elemento e' a sua volta uno stage.
    pub parallel: Vec<Stage>,
}

/// Una pipeline declarative completa, ricavata da un Jenkinsfile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pipeline {
    /// Nome leggibile (di solito il nome del file).
    pub name: String,
    /// Percorso sul disco, se caricata da file.
    pub path: Option<String>,
    /// Agent globale (`any`, `none`, `label '…'`, `docker …`).
    pub agent: Option<String>,
    /// Variabili d'ambiente dichiarate (`environment { … }`).
    pub environment: Vec<KeyVal>,
    /// Parametri dichiarati (`parameters { … }`), come riassunti.
    pub parameters: Vec<String>,
    /// Opzioni (`options { … }`), come riassunti.
    pub options: Vec<String>,
    /// Trigger della pipeline.
    pub triggers: Vec<Trigger>,
    /// Stage di primo livello (in sequenza).
    pub stages: Vec<Stage>,
    /// Condizioni `post { … }` presenti (always, success, failure, …).
    pub post: Vec<String>,
    /// Sorgente grezza del Jenkinsfile.
    pub source: String,
}

/// Coppia chiave/valore (per environment).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyVal {
    pub key: String,
    pub value: String,
}

/// Esito di una build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuildResult {
    Success,
    Failure,
    Unstable,
    Aborted,
    Running,
}

/// Tempo speso da una build in un singolo stage (per la timeline).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageRun {
    pub name: String,
    /// Durata in millisecondi.
    pub duration_ms: u64,
    pub result: BuildResult,
}

/// Una singola build nella cronologia.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Build {
    /// Numero progressivo (#42).
    pub number: u32,
    pub result: BuildResult,
    /// Istante di avvio (unix, secondi).
    pub started_unix: i64,
    /// Durata totale in millisecondi.
    pub duration_ms: u64,
    /// Cosa ha avviato la build (testo leggibile).
    pub cause: String,
    /// Commit/ref associato (finto ma stabile).
    pub commit: String,
    /// Tempi per stage.
    pub stages: Vec<StageRun>,
}

/// Un artifact prodotto da una build (foglia dell'albero file).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    /// Percorso relativo nell'archivio della build (es. `dist/app.zip`).
    pub path: String,
    /// Dimensione in byte.
    pub size: u64,
}
