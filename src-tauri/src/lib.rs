//! Backend Tauri di Jenkins Studio: espone alla UI i comandi di `jenkins-studio-core`.
//!
//! Ogni comando e' un sottile adattatore: chiama il core (Rust puro) e converte
//! gli eventuali errori in stringhe leggibili per il frontend. Nessuno stato
//! lato server: la UI tiene le pipeline (con il loro sorgente) e le ripassa ai
//! comandi che ne hanno bisogno (storia, artifact, diff).

use jenkins_studio_core::cron::CronPlan;
use jenkins_studio_core::diff::PipelineDiff;
use jenkins_studio_core::model::{Artifact, Build, Pipeline};
use jenkins_studio_core::{cron, diff, history, pipeline, samples};
use std::path::Path;

/// Converte un errore in stringa per la UI.
fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Carica le pipeline d'esempio incorporate (l'app e' viva al primo avvio).
#[tauri::command]
fn load_samples() -> Vec<Pipeline> {
    samples::all()
        .iter()
        .map(|s| pipeline::parse(s.name, s.source))
        .collect()
}

/// Analizza un Jenkinsfile gia' in memoria.
#[tauri::command]
fn parse_pipeline(name: String, source: String) -> Pipeline {
    pipeline::parse(&name, &source)
}

/// Apre un Jenkinsfile dal disco e lo analizza.
#[tauri::command]
fn open_pipeline(path: String) -> Result<Pipeline, String> {
    let source = std::fs::read_to_string(&path).map_err(err)?;
    let name = Path::new(&path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Jenkinsfile")
        .to_string();
    let mut p = pipeline::parse(&name, &source);
    p.path = Some(path);
    Ok(p)
}

/// Calcola il piano di un'espressione cron (prossime esecuzioni + heatmap).
#[tauri::command]
fn cron_plan(expr: String, count: usize) -> CronPlan {
    cron::plan(&expr, count)
}

/// Cronologia (simulata, deterministica) delle build di una pipeline.
#[tauri::command]
fn build_history(name: String, source: String, count: u32) -> Vec<Build> {
    let p = pipeline::parse(&name, &source);
    history::build_history(&p, count)
}

/// Artifact (simulati, deterministici) di una build.
#[tauri::command]
fn list_artifacts(name: String, source: String, number: u32) -> Vec<Artifact> {
    let p = pipeline::parse(&name, &source);
    history::artifacts(&p, number)
}

/// Diff strutturale tra due pipeline.
#[tauri::command]
fn diff_pipelines(
    left_name: String,
    left_source: String,
    right_name: String,
    right_source: String,
) -> PipelineDiff {
    let l = pipeline::parse(&left_name, &left_source);
    let r = pipeline::parse(&right_name, &right_source);
    diff::diff(&l, &r)
}

/// Punto di ingresso dell'app Tauri.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            load_samples,
            parse_pipeline,
            open_pipeline,
            cron_plan,
            build_history,
            list_artifacts,
            diff_pipelines,
        ])
        .run(tauri::generate_context!())
        .expect("errore irreversibile all'avvio di Jenkins Studio");
}
