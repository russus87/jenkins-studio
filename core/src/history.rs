//! Simulatore deterministico di build history e artifact.
//!
//! Jenkins Studio funziona **offline**: senza un server reale, generiamo una
//! cronologia plausibile a partire dalla struttura della pipeline. Tutto e'
//! seminato da un hash del nome (vedi [`crate::fnv1a`]), quindi la stessa
//! pipeline mostra sempre la stessa storia (niente sfarfallio tra un avvio e
//! l'altro). Quando ci sara' il connettore REST, questo modulo verra'
//! semplicemente sostituito dai dati veri: l'interfaccia resta identica.

use crate::fnv1a;
use crate::model::*;
use chrono::Local;

/// Piccolo generatore pseudo-casuale deterministico (xorshift64*).
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed | 1)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    /// Intero in [0, n).
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
}

/// Genera `count` build per la pipeline data (la #1 e' la piu' vecchia,
/// l'ultima e' la piu' recente; l'array torna in ordine decrescente di numero).
pub fn build_history(pipe: &Pipeline, count: u32) -> Vec<Build> {
    let seed = fnv1a(&format!("hist:{}", pipe.name));
    let mut rng = Rng::new(seed);
    let stage_names = leaf_stage_names(pipe);

    let now = Local::now().timestamp();
    // Cadenza media tra build: tra 30 minuti e ~6 ore.
    let cadence = 1800 + rng.below(20_000) as i64;

    let mut builds = Vec::with_capacity(count as usize);
    for i in 0..count {
        let number = count - i; // l'ultima generata e' la piu' recente
        // Quanto indietro nel tempo (con un po' di jitter).
        let back = (i as i64) * cadence + rng.below(cadence as u64) as i64;
        let started = now - back;

        // Esito: per lo piu' verde, con qualche fallimento/instabile.
        let roll = rng.below(100);
        let mut result = if i == 0 && rng.below(6) == 0 {
            BuildResult::Running // a volte l'ultima e' ancora in corso
        } else if roll < 74 {
            BuildResult::Success
        } else if roll < 86 {
            BuildResult::Unstable
        } else if roll < 96 {
            BuildResult::Failure
        } else {
            BuildResult::Aborted
        };

        // Tempi per stage. Se la build fallisce, fallisce su uno stage e i
        // successivi non girano.
        let fail_at = if result == BuildResult::Failure {
            rng.below(stage_names.len().max(1) as u64) as usize
        } else {
            usize::MAX
        };

        let mut stages = Vec::new();
        let mut total = 0u64;
        for (idx, name) in stage_names.iter().enumerate() {
            if idx > fail_at {
                break; // gli stage dopo il fallimento non partono
            }
            let base = 4_000 + rng.below(120_000); // 4s..2min
            let sr = if idx == fail_at {
                StageRun { name: name.clone(), duration_ms: base, result: BuildResult::Failure }
            } else if result == BuildResult::Running && idx == stage_names.len() - 1 {
                StageRun { name: name.clone(), duration_ms: base / 2, result: BuildResult::Running }
            } else {
                StageRun { name: name.clone(), duration_ms: base, result: BuildResult::Success }
            };
            total += sr.duration_ms;
            stages.push(sr);
        }

        if stages.is_empty() {
            // Pipeline senza stage: durata minima.
            total = 1500;
            result = BuildResult::Success;
        }

        builds.push(Build {
            number,
            result,
            started_unix: started,
            duration_ms: total,
            cause: cause_for(pipe, &mut rng),
            commit: fake_commit(&mut rng),
            stages,
        });
    }
    builds
}

/// Genera l'elenco di artifact prodotti da una build (deterministico per build).
pub fn artifacts(pipe: &Pipeline, build_number: u32) -> Vec<Artifact> {
    let seed = fnv1a(&format!("art:{}:{}", pipe.name, build_number));
    let mut rng = Rng::new(seed);

    let mut out = Vec::new();
    // Un set plausibile di output a seconda di "cosa fa" la pipeline.
    let hints = pipeline_hints(pipe);

    if hints.docker {
        out.push(art(&mut rng, "reports/image-scan.json", 8_000, 60_000));
    }
    if hints.node {
        out.push(art(&mut rng, "dist/bundle.js", 200_000, 2_000_000));
        out.push(art(&mut rng, "dist/bundle.js.map", 400_000, 3_000_000));
        out.push(art(&mut rng, "coverage/lcov.info", 10_000, 200_000));
    }
    if hints.rust {
        out.push(art(&mut rng, "target/release/app", 2_000_000, 18_000_000));
    }
    if hints.maven {
        out.push(art(&mut rng, "target/app.jar", 1_000_000, 40_000_000));
        out.push(art(&mut rng, "target/surefire-reports/results.xml", 5_000, 80_000));
    }
    // Sempre presenti: log e un archivio.
    out.push(art(&mut rng, "build.log", 2_000, 400_000));
    out.push(art(&mut rng, "artifacts/release.tar.gz", 500_000, 50_000_000));
    out.push(art(&mut rng, "reports/junit.xml", 4_000, 120_000));

    out
}

fn art(rng: &mut Rng, path: &str, lo: u64, hi: u64) -> Artifact {
    Artifact {
        path: path.to_string(),
        size: lo + rng.below(hi - lo),
    }
}

struct Hints {
    docker: bool,
    node: bool,
    rust: bool,
    maven: bool,
}

/// Indovina la "tecnologia" della pipeline guardando i passi (per artifact plausibili).
fn pipeline_hints(pipe: &Pipeline) -> Hints {
    let mut text = pipe.source.to_lowercase();
    text.push(' ');
    Hints {
        docker: text.contains("docker") || text.contains("kaniko"),
        node: text.contains("npm") || text.contains("yarn") || text.contains("node"),
        rust: text.contains("cargo") || text.contains("rustc"),
        maven: text.contains("mvn") || text.contains("maven") || text.contains("gradle"),
    }
}

/// Nomi degli stage foglia (i rami paralleli contano come stage separati).
fn leaf_stage_names(pipe: &Pipeline) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(stages: &[Stage], out: &mut Vec<String>) {
        for s in stages {
            if s.parallel.is_empty() {
                out.push(s.name.clone());
            } else {
                walk(&s.parallel, out);
            }
        }
    }
    walk(&pipe.stages, &mut out);
    if out.is_empty() {
        out.push("build".into());
    }
    out
}

fn cause_for(_pipe: &Pipeline, rng: &mut Rng) -> String {
    let causes = [
        "Avviata dal timer (cron)",
        "Push su branch main",
        "Avviata a mano da admin",
        "A monte: lib #seguito",
        "Modifica rilevata da SCM",
    ];
    causes[rng.below(causes.len() as u64) as usize].to_string()
}

fn fake_commit(rng: &mut Rng) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    let mut s = String::with_capacity(8);
    for _ in 0..8 {
        s.push(HEX[rng.below(16) as usize] as char);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline;

    fn demo() -> Pipeline {
        pipeline::parse(
            "Demo",
            "pipeline { stages { stage('Build'){ steps { sh 'npm ci' } } stage('Test'){ steps { sh 'npm test' } } } }",
        )
    }

    #[test]
    fn deterministic_history() {
        let p = demo();
        let a = build_history(&p, 20);
        let b = build_history(&p, 20);
        assert_eq!(a.len(), 20);
        // Stessa pipeline -> stessa storia.
        assert_eq!(a[0].number, b[0].number);
        assert_eq!(a[0].result, b[0].result);
        assert_eq!(a[5].commit, b[5].commit);
        // Numerazione decrescente.
        assert_eq!(a[0].number, 20);
        assert_eq!(a[19].number, 1);
    }

    #[test]
    fn artifacts_are_stable() {
        let p = demo();
        let a = artifacts(&p, 7);
        let b = artifacts(&p, 7);
        assert_eq!(a.len(), b.len());
        assert_eq!(a[0].path, b[0].path);
        assert_eq!(a[0].size, b[0].size);
        // npm -> dist/bundle.js presente.
        assert!(a.iter().any(|x| x.path.contains("bundle.js")));
    }
}
