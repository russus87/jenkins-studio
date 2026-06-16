// Stato globale dell'app (runes Svelte 5). Un solo oggetto reattivo condiviso.
import { loadSamples, openPipeline } from "./api.js";

export const app = $state({
  pipelines: [], // tutte le pipeline caricate (esempi + aperte dal disco)
  loading: false, // caricamento iniziale
  view: "pipelines", // sezione attiva
  selectedIndex: 0, // pipeline selezionata (indice in pipelines)
  selectedBuild: null, // numero build scelto (per la vista Artifact)
});

// Carica (una volta) le pipeline d'esempio incorporate nel backend.
export async function loadInitial() {
  if (app.pipelines.length || app.loading) return;
  app.loading = true;
  try {
    app.pipelines = await loadSamples();
  } finally {
    app.loading = false;
  }
}

// La pipeline attualmente selezionata (o null).
export function selected() {
  return app.pipelines[app.selectedIndex] ?? null;
}

export function selectPipeline(i) {
  app.selectedIndex = i;
}

// Apre un Jenkinsfile dal disco, lo aggiunge e lo seleziona.
export async function addFromDisk(path) {
  const p = await openPipeline(path);
  app.pipelines = [...app.pipelines, p];
  app.selectedIndex = app.pipelines.length - 1;
  return p;
}

// --- Formattatori condivisi ---

// Durata in ms -> "1m 23s" / "12s".
export function fmtDuration(ms) {
  const s = Math.round(ms / 1000);
  if (s < 60) return `${s}s`;
  const m = Math.floor(s / 60);
  const r = s % 60;
  if (m < 60) return r ? `${m}m ${r}s` : `${m}m`;
  const h = Math.floor(m / 60);
  return `${h}h ${m % 60}m`;
}

// Byte -> "1.2 MB".
export function fmtBytes(b) {
  if (b < 1024) return `${b} B`;
  const u = ["KB", "MB", "GB"];
  let v = b / 1024;
  let i = 0;
  while (v >= 1024 && i < u.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(v < 10 ? 1 : 0)} ${u[i]}`;
}

// Timestamp unix (s) -> "fra poco / 3h fa / 2g fa" rispetto a ora.
export function fmtRelative(unixSec) {
  const now = Date.now() / 1000;
  const d = unixSec - now;
  const abs = Math.abs(d);
  const suffix = d >= 0 ? "" : " fa";
  const prefix = d >= 0 ? "tra " : "";
  let val, unit;
  if (abs < 60) return d >= 0 ? "tra poco" : "ora";
  if (abs < 3600) {
    val = Math.round(abs / 60);
    unit = "min";
  } else if (abs < 86400) {
    val = Math.round(abs / 3600);
    unit = "h";
  } else {
    val = Math.round(abs / 86400);
    unit = "g";
  }
  return `${prefix}${val}${unit}${suffix}`;
}

// Timestamp unix (s) -> data/ora locale compatta.
export function fmtDateTime(unixSec) {
  const d = new Date(unixSec * 1000);
  return d.toLocaleString("it-IT", {
    day: "2-digit",
    month: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}
