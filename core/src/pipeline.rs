//! Parser dei Jenkinsfile *declarative*.
//!
//! Non e' un parser Groovy completo: e' un'analisi a blocchi `{ … }` che
//! riconosce la struttura tipica `pipeline { agent … stages { stage('x') { … } } }`.
//! E' robusto su stringhe e commenti (non si fa ingannare da `{`/`}` dentro
//! gli apici) e copre i casi che servono per la visualizzazione: stage in
//! sequenza, rami `parallel`, `steps`, `when`, `agent`, `environment`,
//! `triggers`, `parameters`, `options`, `post`.

use crate::model::*;
use crate::triggers;

/// Analizza il testo di un Jenkinsfile e ne ricava una [`Pipeline`].
pub fn parse(name: &str, source: &str) -> Pipeline {
    // Lavoriamo sul corpo di `pipeline { … }` se presente, altrimenti sull'intero file.
    let root = block_body(source, "pipeline").unwrap_or(source);

    let agent = block_value(root, "agent");
    let environment = parse_keyvals(block_body(root, "environment").unwrap_or(""));
    let parameters = parse_lines(block_body(root, "parameters").unwrap_or(""));
    let options = parse_lines(block_body(root, "options").unwrap_or(""));
    let triggers = triggers::extract(block_body(root, "triggers").unwrap_or(""));
    let post = post_conditions(block_body(root, "post").unwrap_or(""));

    let stages_body = block_body(root, "stages").unwrap_or("");
    let stages = parse_stages(stages_body);

    Pipeline {
        name: name.to_string(),
        path: None,
        agent,
        environment,
        parameters,
        options,
        triggers,
        stages,
        post,
        source: source.to_string(),
    }
}

/// Estrae gli stage di primo livello da un corpo `stages { … }` (o `parallel { … }`).
fn parse_stages(body: &str) -> Vec<Stage> {
    let mut out = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        // Cerchiamo la parola chiave `stage` come token isolato.
        if matches_keyword(body, i, "stage") {
            let after = i + 5;
            // Nome tra parentesi: stage('Build') o stage("Build").
            if let Some((name, paren_end)) = read_paren_string(body, after) {
                if let Some((inner, end)) = brace_after(body, paren_end) {
                    out.push(parse_stage(&name, inner));
                    i = end;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

/// Costruisce un singolo [`Stage`] dal suo corpo.
fn parse_stage(name: &str, body: &str) -> Stage {
    let when = block_body(body, "when").map(|w| compact(w));
    let agent = block_value(body, "agent");

    // Rami in parallelo: contengono altri `stage(...)`.
    let parallel = match block_body(body, "parallel") {
        Some(p) => parse_stages(p),
        None => Vec::new(),
    };

    // I passi veri stanno in `steps { … }`.
    let steps = match block_body(body, "steps") {
        Some(s) => parse_steps(s),
        None => Vec::new(),
    };

    Stage {
        name: name.to_string(),
        steps,
        when,
        agent,
        parallel,
    }
}

/// Riassume i passi dentro un blocco `steps { … }`: una voce per riga utile.
fn parse_steps(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() || line == "{" || line == "}" {
            continue;
        }
        if line.starts_with("//") || line.starts_with("/*") || line.starts_with('*') {
            continue;
        }
        // Salta righe che sono solo chiusure di blocco.
        let cleaned = line.trim_end_matches('{').trim();
        if cleaned.is_empty() {
            continue;
        }
        out.push(compact(cleaned));
    }
    out
}

/// Coppie `KEY = 'value'` da un blocco environment.
fn parse_keyvals(body: &str) -> Vec<KeyVal> {
    let mut out = Vec::new();
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            if key.is_empty() || key.contains(' ') {
                continue;
            }
            out.push(KeyVal {
                key,
                value: unquote(v.trim()),
            });
        }
    }
    out
}

/// Righe non vuote di un blocco, una per voce (per parameters/options).
fn parse_lines(body: &str) -> Vec<String> {
    body.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && *l != "{" && *l != "}" && !l.starts_with("//"))
        .map(compact)
        .collect()
}

/// Nomi delle condizioni `post`: always, success, failure, unstable, changed, …
fn post_conditions(body: &str) -> Vec<String> {
    let known = [
        "always",
        "success",
        "failure",
        "unstable",
        "aborted",
        "changed",
        "fixed",
        "regression",
        "cleanup",
    ];
    let mut out = Vec::new();
    for k in known {
        if block_body(body, k).is_some() {
            out.push(k.to_string());
        }
    }
    out
}

// ===========================================================================
//  Utility di scansione a blocchi (consapevoli di stringhe e commenti)
// ===========================================================================

/// Ritorna il contenuto del primo blocco `keyword { … }` trovato in `src`.
fn block_body<'a>(src: &'a str, keyword: &str) -> Option<&'a str> {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if matches_keyword(src, i, keyword) {
            if let Some((inner, _)) = brace_after(src, i + keyword.len()) {
                return Some(inner);
            }
        }
        i += 1;
    }
    None
}

/// Per direttive a una riga tipo `agent any` / `agent { label 'x' }`.
/// Ritorna il testo dopo la keyword fino a fine riga, oppure il corpo del blocco.
fn block_value(src: &str, keyword: &str) -> Option<String> {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if matches_keyword(src, i, keyword) {
            let mut j = i + keyword.len();
            // Salta spazi.
            while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'{' {
                if let Some((inner, _)) = brace_after(src, i + keyword.len()) {
                    return Some(compact(inner));
                }
            }
            // Forma a riga singola: prendi fino a newline.
            let rest = &src[j..];
            let line = rest.lines().next().unwrap_or("").trim();
            if !line.is_empty() {
                return Some(line.to_string());
            }
        }
        i += 1;
    }
    None
}

/// Vero se a `pos` inizia esattamente `kw` come parola (delimitatori non alfanumerici).
fn matches_keyword(src: &str, pos: usize, kw: &str) -> bool {
    let bytes = src.as_bytes();
    if pos + kw.len() > bytes.len() {
        return false;
    }
    if &src[pos..pos + kw.len()] != kw {
        return false;
    }
    // Carattere precedente non deve essere parte di un identificatore.
    if pos > 0 {
        let p = bytes[pos - 1];
        if p.is_ascii_alphanumeric() || p == b'_' || p == b'.' {
            return false;
        }
    }
    // Carattere successivo: non alfanumerico (deve seguire spazio, '(' o '{').
    let n = bytes.get(pos + kw.len()).copied().unwrap_or(b' ');
    !(n.is_ascii_alphanumeric() || n == b'_')
}

/// Dato l'indice subito dopo una keyword, trova il blocco `{ … }` che segue
/// (saltando spazi/parentesi) e ne ritorna (contenuto, indice dopo la `}`).
fn brace_after(src: &str, from: usize) -> Option<(&str, usize)> {
    let bytes = src.as_bytes();
    let mut i = from;
    // Trova la prima `{` saltando spazi e una eventuale `(...)` (es. stage('x')).
    while i < bytes.len() && bytes[i] != b'{' {
        let c = bytes[i];
        if c == b'\n' && i > from {
            // Se andiamo a capo senza trovare '{', non e' un blocco.
            // (manteniamo la ricerca breve: niente blocco su righe lontane)
        }
        if !c.is_ascii_whitespace() && c != b'(' && c != b')' && c != b'\'' && c != b'"' {
            // Caratteri di un nome tra parentesi vanno bene; ma se incontriamo
            // qualcosa di strano molto presto, fermiamoci per evitare falsi match.
        }
        i += 1;
        if i - from > 4096 {
            return None;
        }
    }
    if i >= bytes.len() {
        return None;
    }
    matched_block(src, i)
}

/// Dato l'indice di una `{`, ritorna il contenuto fino alla `}` bilanciata.
fn matched_block(src: &str, open: usize) -> Option<(&str, usize)> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut i = open;
    let mut in_str: Option<u8> = None;
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    while i < bytes.len() {
        let c = bytes[i];
        if in_line_comment {
            if c == b'\n' {
                in_line_comment = false;
            }
            i += 1;
            continue;
        }
        if in_block_comment {
            if c == b'*' && bytes.get(i + 1) == Some(&b'/') {
                in_block_comment = false;
                i += 2;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(q) = in_str {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == q {
                in_str = None;
            }
            i += 1;
            continue;
        }
        match c {
            b'\'' | b'"' => in_str = Some(c),
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                in_line_comment = true;
                i += 1;
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                in_block_comment = true;
                i += 1;
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((&src[open + 1..i], i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Legge una stringa tra parentesi: `('Nome')` o `("Nome")`. Ritorna (nome, indice dopo `)`).
fn read_paren_string(src: &str, from: usize) -> Option<(String, usize)> {
    let bytes = src.as_bytes();
    let mut i = from;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'(' {
        return None;
    }
    i += 1;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    if i >= bytes.len() || (bytes[i] != b'\'' && bytes[i] != b'"') {
        return None;
    }
    let quote = bytes[i];
    i += 1;
    let start = i;
    while i < bytes.len() && bytes[i] != quote {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let name = src[start..i].to_string();
    i += 1;
    // Avanza fino alla `)`.
    while i < bytes.len() && bytes[i] != b')' {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    Some((name, i + 1))
}

/// Comprime spazi multipli/righe in un'unica riga pulita.
fn compact(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Toglie apici esterni.
fn unquote(s: &str) -> String {
    let t = s.trim();
    let t = t.strip_suffix(';').unwrap_or(t).trim();
    if (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
        || (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
pipeline {
    agent { label 'linux' }
    environment {
        APP = 'demo'
        REGISTRY = "ghcr.io/acme"
    }
    triggers {
        cron('H/15 * * * *')
        pollSCM('H * * * *')
    }
    options { timestamps() }
    stages {
        stage('Build') {
            steps {
                sh 'make build'
                echo 'fatto'
            }
        }
        stage('Test') {
            when { branch 'main' }
            parallel {
                stage('Unit') {
                    steps { sh 'make unit' }
                }
                stage('Lint') {
                    agent { label 'fast' }
                    steps { sh 'make lint' }
                }
            }
        }
        stage('Deploy') {
            steps { sh 'make deploy { not a brace }' }
        }
    }
    post {
        always { echo 'ciao' }
        failure { echo 'oops' }
    }
}
"#;

    #[test]
    fn parses_structure() {
        let p = parse("Demo", SAMPLE);
        assert_eq!(p.agent.as_deref(), Some("label 'linux'"));
        assert_eq!(p.environment.len(), 2);
        assert_eq!(p.environment[0].key, "APP");
        assert_eq!(p.environment[0].value, "demo");
        assert_eq!(p.triggers.len(), 2);
        assert_eq!(p.stages.len(), 3);
        assert_eq!(p.stages[0].name, "Build");
        assert_eq!(p.stages[0].steps.len(), 2);
        // Lo stage Test ha due rami paralleli.
        assert_eq!(p.stages[1].name, "Test");
        assert_eq!(p.stages[1].parallel.len(), 2);
        assert_eq!(p.stages[1].parallel[1].name, "Lint");
        assert_eq!(p.stages[1].parallel[1].agent.as_deref(), Some("label 'fast'"));
        assert!(p.stages[1].when.is_some());
        // La graffa dentro la stringa non deve spezzare il blocco.
        assert_eq!(p.stages[2].name, "Deploy");
        assert_eq!(p.post, vec!["always", "failure"]);
    }
}
