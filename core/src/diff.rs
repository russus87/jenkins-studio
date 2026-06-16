//! Diff *strutturale* tra due pipeline.
//!
//! Non confronta il testo riga per riga: confronta la struttura ricavata dal
//! parser (stage per nome, passi, environment, trigger, agent). Cosi' il
//! risultato e' leggibile anche se cambia la formattazione del Jenkinsfile.

use crate::model::Pipeline;
use serde::{Deserialize, Serialize};

/// Come e' cambiato un elemento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeKind {
    /// Presente solo a destra.
    Added,
    /// Presente solo a sinistra.
    Removed,
    /// Presente in entrambe ma diverso.
    Changed,
    /// Identico.
    Same,
}

/// Differenza a livello di stage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageDiff {
    pub name: String,
    pub kind: ChangeKind,
    /// Passi nella versione di sinistra.
    pub left_steps: Vec<String>,
    /// Passi nella versione di destra.
    pub right_steps: Vec<String>,
}

/// Differenza tra due valori semplici (env var, trigger, agent…).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineDiff {
    pub kind: ChangeKind,
    pub label: String,
    pub left: Option<String>,
    pub right: Option<String>,
}

/// Risultato completo del confronto.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineDiff {
    pub left_name: String,
    pub right_name: String,
    pub stages: Vec<StageDiff>,
    pub environment: Vec<LineDiff>,
    pub triggers: Vec<LineDiff>,
    pub agent: Option<LineDiff>,
    /// Conteggi (aggiunti, rimossi, modificati) sugli stage.
    pub added: u32,
    pub removed: u32,
    pub changed: u32,
}

/// Confronta `left` e `right` e produce un [`PipelineDiff`].
pub fn diff(left: &Pipeline, right: &Pipeline) -> PipelineDiff {
    let mut stages = Vec::new();
    let (mut added, mut removed, mut changed) = (0, 0, 0);

    // Mappa nome -> passi piatti, per entrambe le pipeline.
    let lmap = flat_stage_steps(left);
    let rmap = flat_stage_steps(right);

    // Ordine: prima gli stage di sinistra (mantiene l'ordine originale),
    // poi quelli nuovi di destra non ancora visti.
    let mut seen = std::collections::HashSet::new();
    for (name, lsteps) in &lmap {
        seen.insert(name.clone());
        match rmap.iter().find(|(n, _)| n == name) {
            Some((_, rsteps)) => {
                let kind = if lsteps == rsteps {
                    ChangeKind::Same
                } else {
                    changed += 1;
                    ChangeKind::Changed
                };
                stages.push(StageDiff {
                    name: name.clone(),
                    kind,
                    left_steps: lsteps.clone(),
                    right_steps: rsteps.clone(),
                });
            }
            None => {
                removed += 1;
                stages.push(StageDiff {
                    name: name.clone(),
                    kind: ChangeKind::Removed,
                    left_steps: lsteps.clone(),
                    right_steps: vec![],
                });
            }
        }
    }
    for (name, rsteps) in &rmap {
        if !seen.contains(name) {
            added += 1;
            stages.push(StageDiff {
                name: name.clone(),
                kind: ChangeKind::Added,
                left_steps: vec![],
                right_steps: rsteps.clone(),
            });
        }
    }

    let environment = diff_pairs(
        left.environment.iter().map(|k| (k.key.clone(), k.value.clone())).collect(),
        right.environment.iter().map(|k| (k.key.clone(), k.value.clone())).collect(),
    );

    let triggers = diff_pairs(
        left.triggers.iter().map(|t| (t.raw.clone(), t.raw.clone())).collect(),
        right.triggers.iter().map(|t| (t.raw.clone(), t.raw.clone())).collect(),
    );

    let agent = match (&left.agent, &right.agent) {
        (a, b) if a == b => None,
        (a, b) => Some(LineDiff {
            kind: ChangeKind::Changed,
            label: "agent".into(),
            left: a.clone(),
            right: b.clone(),
        }),
    };

    PipelineDiff {
        left_name: left.name.clone(),
        right_name: right.name.clone(),
        stages,
        environment,
        triggers,
        agent,
        added,
        removed,
        changed,
    }
}

/// Appiattisce gli stage (anche i rami paralleli) in coppie (nome, passi).
fn flat_stage_steps(p: &Pipeline) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    fn walk(stages: &[crate::model::Stage], prefix: &str, out: &mut Vec<(String, Vec<String>)>) {
        for s in stages {
            let name = if prefix.is_empty() {
                s.name.clone()
            } else {
                format!("{prefix} › {}", s.name)
            };
            if !s.parallel.is_empty() {
                walk(&s.parallel, &name, out);
            } else {
                out.push((name, s.steps.clone()));
            }
        }
    }
    walk(&p.stages, "", &mut out);
    out
}

/// Confronta due liste di coppie chiave/valore.
fn diff_pairs(left: Vec<(String, String)>, right: Vec<(String, String)>) -> Vec<LineDiff> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (k, lv) in &left {
        seen.insert(k.clone());
        match right.iter().find(|(rk, _)| rk == k) {
            Some((_, rv)) if rv == lv => {}
            Some((_, rv)) => out.push(LineDiff {
                kind: ChangeKind::Changed,
                label: k.clone(),
                left: Some(lv.clone()),
                right: Some(rv.clone()),
            }),
            None => out.push(LineDiff {
                kind: ChangeKind::Removed,
                label: k.clone(),
                left: Some(lv.clone()),
                right: None,
            }),
        }
    }
    for (k, rv) in &right {
        if !seen.contains(k) {
            out.push(LineDiff {
                kind: ChangeKind::Added,
                label: k.clone(),
                left: None,
                right: Some(rv.clone()),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline;

    #[test]
    fn detects_changes() {
        let a = pipeline::parse(
            "A",
            "pipeline { stages { stage('Build'){ steps { sh 'a' } } stage('Old'){ steps { sh 'x' } } } }",
        );
        let b = pipeline::parse(
            "B",
            "pipeline { stages { stage('Build'){ steps { sh 'b' } } stage('New'){ steps { sh 'y' } } } }",
        );
        let d = diff(&a, &b);
        assert_eq!(d.changed, 1); // Build cambia
        assert_eq!(d.removed, 1); // Old via
        assert_eq!(d.added, 1); // New
    }
}
