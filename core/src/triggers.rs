//! Estrazione e classificazione dei trigger dal blocco `triggers { … }`.

use crate::model::{Trigger, TriggerKind};

/// Ricava i trigger dal corpo di un blocco `triggers { … }`.
pub fn extract(body: &str) -> Vec<Trigger> {
    let mut out = Vec::new();
    for raw in body.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(t) = classify(line) {
            out.push(t);
        }
    }
    out
}

/// Classifica una singola riga di trigger.
fn classify(line: &str) -> Option<Trigger> {
    let (kind, name) = if line.starts_with("cron") {
        (TriggerKind::Cron, "cron")
    } else if line.starts_with("pollSCM") {
        (TriggerKind::PollScm, "pollSCM")
    } else if line.starts_with("upstream") {
        (TriggerKind::Upstream, "upstream")
    } else if line.starts_with("githubPush")
        || line.starts_with("gitlab")
        || line.starts_with("bitbucketPush")
        || line.starts_with("githubPullRequests")
    {
        (TriggerKind::ScmPush, "scm")
    } else {
        // Trigger generico: prendi la prima "parola(".
        (TriggerKind::Other, "")
    };

    let expr = arg_string(line).unwrap_or_default();
    let _ = name;
    Some(Trigger {
        kind,
        expr,
        raw: line.to_string(),
    })
}

/// Estrae il primo argomento stringa tra parentesi: `cron('a b c')` -> `a b c`.
/// Per `upstream(upstreamProjects: 'job', …)` ritorna il contenuto tra apici.
fn arg_string(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i] != b'\'' && bytes[i] != b'"' {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let q = bytes[i];
    i += 1;
    let start = i;
    while i < bytes.len() && bytes[i] != q {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    Some(line[start..i].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        let body = "cron('H/15 * * * *')\npollSCM('* * * * *')\nupstream(upstreamProjects: 'lib', threshold: hudson.model.Result.SUCCESS)\ngithubPush()";
        let t = extract(body);
        assert_eq!(t.len(), 4);
        assert_eq!(t[0].kind, TriggerKind::Cron);
        assert_eq!(t[0].expr, "H/15 * * * *");
        assert_eq!(t[1].kind, TriggerKind::PollScm);
        assert_eq!(t[2].kind, TriggerKind::Upstream);
        assert_eq!(t[2].expr, "lib");
        assert_eq!(t[3].kind, TriggerKind::ScmPush);
    }
}
