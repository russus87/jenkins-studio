// Sottile strato sopra ai comandi Tauri del backend Rust.
import { invoke } from "@tauri-apps/api/core";

export const loadSamples = () => invoke("load_samples");
export const parsePipeline = (name, source) => invoke("parse_pipeline", { name, source });
export const openPipeline = (path) => invoke("open_pipeline", { path });
export const cronPlan = (expr, count = 8) => invoke("cron_plan", { expr, count });
export const buildHistory = (name, source, count = 30) =>
  invoke("build_history", { name, source, count });
export const listArtifacts = (name, source, number) =>
  invoke("list_artifacts", { name, source, number });
export const diffPipelines = (leftName, leftSource, rightName, rightSource) =>
  invoke("diff_pipelines", { leftName, leftSource, rightName, rightSource });
