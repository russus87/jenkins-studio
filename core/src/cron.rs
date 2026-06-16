//! Motore cron in **sintassi Jenkins**.
//!
//! Supporta i 5 campi (minuto ora giorno-del-mese mese giorno-della-settimana)
//! con: `*`, valori singoli, liste `a,b`, range `a-b`, step `*/n` e `a-b/n`,
//! gli alias `@yearly @monthly @weekly @daily @midnight @hourly`, e soprattutto
//! il simbolo **`H`** di Jenkins ("hash"): `H`, `H(a-b)`, `H/n`, `H(a-b)/n`.
//!
//! `H` non e' casuale a ogni run: Jenkins lo risolve in un valore *stabile*
//! ricavato da un hash del job, cosi' i job si distribuiscono nel tempo senza
//! accavallarsi. Qui usiamo un hash dell'espressione come seme: stessa stringa
//! -> stessa pianificazione, sempre (vedi [`crate::fnv1a`]).

use crate::fnv1a;
use chrono::{DateTime, Datelike, Duration, Local, Timelike};
use serde::{Deserialize, Serialize};

/// Risultato dell'analisi di un'espressione cron.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronPlan {
    /// Espressione originale.
    pub expr: String,
    /// I 5 campi, dopo aver risolto alias e `H` (per mostrarli "espansi").
    pub fields: Vec<String>,
    /// Descrizione leggibile in italiano.
    pub description: String,
    /// Prossime esecuzioni (unix, secondi).
    pub next: Vec<i64>,
    /// Heatmap settimanale: 7 righe (Lun..Dom) x 24 ore, conteggio esecuzioni
    /// nei prossimi 7 giorni. Appiattita: indice = giorno*24 + ora.
    pub weekly: Vec<u32>,
    /// Valore massimo nella heatmap (per scalare i colori nella UI).
    pub weekly_max: u32,
    /// Totale esecuzioni in 7 giorni.
    pub per_week: u32,
    /// Messaggio d'errore se l'espressione non e' valida.
    pub error: Option<String>,
}

/// Un campo cron compilato: insieme dei valori ammessi nel suo intervallo.
struct Field {
    /// `allowed[v - min]` = true se il valore `v` e' ammesso.
    allowed: Vec<bool>,
    min: u32,
    /// true se il campo era `*` (serve alla regola dom/dow di Vixie).
    star: bool,
    /// Testo espanso per la UI.
    display: String,
}

struct Schedule {
    minute: Field,
    hour: Field,
    dom: Field,
    month: Field,
    dow: Field,
}

/// Analizza un'espressione e calcola tutto il piano (prossime + heatmap).
pub fn plan(expr: &str, next_count: usize) -> CronPlan {
    let now = Local::now();
    match compile(expr) {
        Ok(sched) => {
            let fields = vec![
                sched.minute.display.clone(),
                sched.hour.display.clone(),
                sched.dom.display.clone(),
                sched.month.display.clone(),
                sched.dow.display.clone(),
            ];
            let next = sched.next_fires(now, next_count);
            let (weekly, per_week) = sched.weekly_heatmap(now);
            let weekly_max = weekly.iter().copied().max().unwrap_or(0);
            CronPlan {
                expr: expr.to_string(),
                description: describe(&fields),
                fields,
                next: next.iter().map(|d| d.timestamp()).collect(),
                weekly,
                weekly_max,
                per_week,
                error: None,
            }
        }
        Err(e) => CronPlan {
            expr: expr.to_string(),
            fields: vec![],
            description: String::new(),
            next: vec![],
            weekly: vec![0; 7 * 24],
            weekly_max: 0,
            per_week: 0,
            error: Some(e),
        },
    }
}

/// Compila un'espressione cron (con alias e `H`) in uno [`Schedule`].
fn compile(expr: &str) -> Result<Schedule, String> {
    let trimmed = expr.trim();
    let seed = fnv1a(trimmed);

    // Alias stile @daily: espansi nei 5 campi, con H per distribuire il carico.
    let expanded = match trimmed {
        "@yearly" | "@annually" => "H H H H *".to_string(),
        "@monthly" => "H H H * *".to_string(),
        "@weekly" => "H H * * H".to_string(),
        "@daily" | "@midnight" => "H H * * *".to_string(),
        "@hourly" => "H * * * *".to_string(),
        other => other.to_string(),
    };
    let parts: Vec<&str> = expanded.split_whitespace().collect();
    if parts.len() != 5 {
        return Err(format!(
            "servono 5 campi (minuto ora giorno mese settimana), trovati {}",
            parts.len()
        ));
    }

    let minute = Field::parse(parts[0], 0, 59, seed ^ 1).map_err(|e| format!("minuto: {e}"))?;
    let hour = Field::parse(parts[1], 0, 23, seed ^ 2).map_err(|e| format!("ora: {e}"))?;
    let dom = Field::parse(parts[2], 1, 31, seed ^ 3).map_err(|e| format!("giorno del mese: {e}"))?;
    let month = Field::parse_named(parts[3], 1, 12, seed ^ 4, MONTHS)
        .map_err(|e| format!("mese: {e}"))?;
    let dow = Field::parse_named(parts[4], 0, 7, seed ^ 5, DAYS)
        .map_err(|e| format!("giorno della settimana: {e}"))?;

    Ok(Schedule {
        minute,
        hour,
        dom,
        month,
        dow,
    })
}

const MONTHS: &[(&str, u32)] = &[
    ("jan", 1), ("feb", 2), ("mar", 3), ("apr", 4), ("may", 5), ("jun", 6),
    ("jul", 7), ("aug", 8), ("sep", 9), ("oct", 10), ("nov", 11), ("dec", 12),
];
const DAYS: &[(&str, u32)] = &[
    ("sun", 0), ("mon", 1), ("tue", 2), ("wed", 3), ("thu", 4), ("fri", 5), ("sat", 6),
];

impl Field {
    fn parse(spec: &str, min: u32, max: u32, seed: u64) -> Result<Field, String> {
        Self::parse_named(spec, min, max, seed, &[])
    }

    /// Compila un campo. `names` mappa eventuali nomi (mesi/giorni) a numeri.
    fn parse_named(
        spec: &str,
        min: u32,
        max: u32,
        seed: u64,
        names: &[(&str, u32)],
    ) -> Result<Field, String> {
        let size = (max - min + 1) as usize;
        let mut allowed = vec![false; size];
        let star = spec.trim() == "*";

        for token in spec.split(',') {
            let token = token.trim();
            if token.is_empty() {
                return Err("campo vuoto".into());
            }
            apply_token(token, min, max, seed, names, &mut allowed)?;
        }

        // Per dow: il 7 (domenica alternativa) e' gia' normalizzato a 0 da apply_token.
        if !allowed.iter().any(|&b| b) {
            return Err(format!("nessun valore valido in '{spec}'"));
        }

        let display = if star {
            "*".to_string()
        } else {
            display_field(&allowed, min)
        };
        Ok(Field {
            display,
            allowed,
            min,
            star,
        })
    }

    fn matches(&self, value: u32) -> bool {
        if value < self.min {
            return false;
        }
        let idx = (value - self.min) as usize;
        self.allowed.get(idx).copied().unwrap_or(false)
    }
}

/// Applica un singolo token (`*`, `H`, `a`, `a-b`, `*/n`, `H/n`, `H(a-b)`, …).
fn apply_token(
    token: &str,
    min: u32,
    max: u32,
    seed: u64,
    names: &[(&str, u32)],
    allowed: &mut [bool],
) -> Result<(), String> {
    // Step opzionale dopo '/'.
    let (range_part, step) = match token.split_once('/') {
        Some((r, s)) => {
            let n: u32 = s.parse().map_err(|_| format!("step non numerico: '{s}'"))?;
            if n == 0 {
                return Err("step zero non ammesso".into());
            }
            (r, Some(n))
        }
        None => (token, None),
    };

    // Determina (lo,hi) della base e se c'e' di mezzo un 'H'.
    let (lo, hi, hashed) = if range_part == "*" {
        (min, max, false)
    } else if range_part == "H" {
        (min, max, true)
    } else if let Some(inner) = range_part.strip_prefix("H(").and_then(|s| s.strip_suffix(')')) {
        // H(a-b)
        let (a, b) = parse_range(inner, names)?;
        (a, b, true)
    } else if let Some((a, b)) = range_part.split_once('-') {
        (resolve(a, names)?, resolve(b, names)?, false)
    } else {
        let v = resolve(range_part, names)?;
        (v, v, false)
    };

    if lo > hi || lo < min || hi > max {
        return Err(format!("intervallo {lo}-{hi} fuori da {min}-{max}"));
    }

    match (hashed, step) {
        // H semplice: un valore stabile nell'intervallo.
        (true, None) => set(allowed, min, max, hashed_value(seed, lo, hi)),
        // H/n: offset stabile in [0,n), poi ogni n.
        (true, Some(n)) => {
            let span = hi - lo + 1;
            let start = lo + (hashed_value(seed, 0, (n.min(span)) - 1) - 0);
            let mut v = start;
            while v <= hi {
                set(allowed, min, max, v);
                v += n;
            }
        }
        // a-b/n oppure */n: a partire da lo, ogni n.
        (false, Some(n)) => {
            let mut v = lo;
            while v <= hi {
                set(allowed, min, max, v);
                v += n;
            }
        }
        // intervallo o valore singolo.
        (false, None) => {
            for v in lo..=hi {
                set(allowed, min, max, v);
            }
        }
    }
    Ok(())
}

/// Segna un valore come ammesso, normalizzando 7->0 per il giorno della settimana.
fn set(allowed: &mut [bool], min: u32, max: u32, mut v: u32) {
    if min == 0 && max == 7 && v == 7 {
        v = 0; // domenica
    }
    if v >= min && v <= max {
        let idx = (v - min) as usize;
        if idx < allowed.len() {
            allowed[idx] = true;
        }
    }
}

/// Valore stabile in [lo,hi] derivato dal seme (il "hash" di Jenkins).
fn hashed_value(seed: u64, lo: u32, hi: u32) -> u32 {
    let span = (hi - lo + 1) as u64;
    lo + (seed % span) as u32
}

fn parse_range(s: &str, names: &[(&str, u32)]) -> Result<(u32, u32), String> {
    match s.split_once('-') {
        Some((a, b)) => Ok((resolve(a, names)?, resolve(b, names)?)),
        None => {
            let v = resolve(s, names)?;
            Ok((v, v))
        }
    }
}

/// Risolve un numero o un nome (mese/giorno) in valore numerico.
fn resolve(s: &str, names: &[(&str, u32)]) -> Result<u32, String> {
    let s = s.trim();
    if let Ok(n) = s.parse::<u32>() {
        return Ok(n);
    }
    let low = s.to_ascii_lowercase();
    for (name, val) in names {
        if low.starts_with(name) {
            return Ok(*val);
        }
    }
    Err(format!("valore non riconosciuto: '{s}'"))
}

/// Costruisce una stringa leggibile dei valori ammessi (compatta i range).
fn display_field(allowed: &[bool], min: u32) -> String {
    let vals: Vec<u32> = allowed
        .iter()
        .enumerate()
        .filter(|(_, &b)| b)
        .map(|(i, _)| min + i as u32)
        .collect();
    if vals.is_empty() {
        return "-".into();
    }
    if vals.len() == allowed.len() {
        return "*".into();
    }
    // Comprime sequenze contigue in "a-b".
    let mut parts = Vec::new();
    let mut start = vals[0];
    let mut prev = vals[0];
    for &v in &vals[1..] {
        if v == prev + 1 {
            prev = v;
        } else {
            parts.push(fmt_range(start, prev));
            start = v;
            prev = v;
        }
    }
    parts.push(fmt_range(start, prev));
    parts.join(",")
}

fn fmt_range(a: u32, b: u32) -> String {
    if a == b {
        a.to_string()
    } else {
        format!("{a}-{b}")
    }
}

impl Schedule {
    fn matches(&self, dt: &DateTime<Local>) -> bool {
        if !self.minute.matches(dt.minute()) || !self.hour.matches(dt.hour()) {
            return false;
        }
        if !self.month.matches(dt.month()) {
            return false;
        }
        // dow di chrono: Lun=0..Dom=6 con num_days_from_monday; noi usiamo Dom=0.
        let dow = dt.weekday().num_days_from_sunday();
        let dom_ok = self.dom.matches(dt.day());
        let dow_ok = self.dow.matches(dow);
        // Regola Vixie: se entrambi ristretti, vale OR; altrimenti AND.
        if !self.dom.star && !self.dow.star {
            dom_ok || dow_ok
        } else {
            dom_ok && dow_ok
        }
    }

    /// Le prossime `count` esecuzioni a partire da `from` (escluso il minuto corrente).
    fn next_fires(&self, from: DateTime<Local>, count: usize) -> Vec<DateTime<Local>> {
        let mut out = Vec::with_capacity(count);
        // Parti dal minuto successivo, secondi azzerati.
        let mut t = (from + Duration::minutes(1))
            .with_second(0)
            .and_then(|t| t.with_nanosecond(0))
            .unwrap_or(from);
        // Orizzonte di sicurezza: ~366 giorni.
        let horizon = from + Duration::days(366);
        while out.len() < count && t <= horizon {
            if self.matches(&t) {
                out.push(t);
            }
            t += Duration::minutes(1);
        }
        out
    }

    /// Heatmap dei prossimi 7 giorni: conteggio per (giorno settimana, ora).
    /// Restituisce (griglia 7*24 con indice giorno*24+ora dove giorno 0=Lun, totale).
    fn weekly_heatmap(&self, from: DateTime<Local>) -> (Vec<u32>, u32) {
        let mut grid = vec![0u32; 7 * 24];
        let mut total = 0u32;
        let mut t = from.with_second(0).and_then(|t| t.with_nanosecond(0)).unwrap_or(from);
        let end = from + Duration::days(7);
        while t < end {
            if self.matches(&t) {
                let day = t.weekday().num_days_from_monday() as usize; // 0=Lun
                let hour = t.hour() as usize;
                grid[day * 24 + hour] += 1;
                total += 1;
            }
            t += Duration::minutes(1);
        }
        (grid, total)
    }
}

/// Descrizione in italiano, best-effort, a partire dai campi espansi.
fn describe(fields: &[String]) -> String {
    if fields.len() != 5 {
        return String::new();
    }
    let (m, h, dom, mon, dow) = (&fields[0], &fields[1], &fields[2], &fields[3], &fields[4]);
    let mut parts = Vec::new();

    // Minuti/ore.
    if m == "*" && h == "*" {
        parts.push("ogni minuto".to_string());
    } else if h == "*" {
        parts.push(format!("al minuto {m} di ogni ora"));
    } else if m == "*" {
        parts.push(format!("ogni minuto nelle ore {h}"));
    } else {
        parts.push(format!("alle {h}:{}", pad(m)));
    }

    // Giorni.
    if dom != "*" {
        parts.push(format!("il giorno {dom} del mese"));
    }
    if dow != "*" {
        parts.push(format!("nei giorni (sett.) {}", day_names(dow)));
    }
    if mon != "*" {
        parts.push(format!("nei mesi {mon}"));
    }
    parts.join(", ")
}

fn pad(s: &str) -> String {
    // Per i minuti "5" -> "05" solo se valore singolo numerico.
    if let Ok(n) = s.parse::<u32>() {
        format!("{n:02}")
    } else {
        s.to_string()
    }
}

fn day_names(spec: &str) -> String {
    let names = ["Dom", "Lun", "Mar", "Mer", "Gio", "Ven", "Sab"];
    let mut out = Vec::new();
    for part in spec.split(',') {
        if let Some((a, b)) = part.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) {
                out.push(format!("{}-{}", names.get(a).unwrap_or(&"?"), names.get(b).unwrap_or(&"?")));
                continue;
            }
        }
        if let Ok(n) = part.parse::<usize>() {
            out.push(names.get(n).unwrap_or(&"?").to_string());
        } else {
            out.push(part.to_string());
        }
    }
    out.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_15_minutes() {
        let p = plan("H/15 * * * *", 5);
        assert!(p.error.is_none());
        assert_eq!(p.next.len(), 5);
        // I minuti devono essere distanziati di 15 e stabili.
        let mins: Vec<i64> = p.next.windows(2).map(|w| (w[1] - w[0]) / 60).collect();
        for d in mins {
            assert_eq!(d, 15, "intervallo atteso 15 minuti");
        }
        assert!(p.per_week > 0);
    }

    #[test]
    fn stable_hash() {
        // Stessa espressione -> stessa pianificazione (H deterministico).
        let a = plan("H 4 * * *", 3);
        let b = plan("H 4 * * *", 3);
        assert_eq!(a.fields, b.fields);
        assert_eq!(a.next, b.next);
    }

    #[test]
    fn range_and_list() {
        let p = plan("0 9-17 * * 1-5", 10);
        assert!(p.error.is_none());
        assert_eq!(p.fields[1], "9-17");
        assert_eq!(p.fields[4], "1-5");
    }

    #[test]
    fn rejects_bad() {
        assert!(plan("* * *", 3).error.is_some());
        assert!(plan("99 * * * *", 3).error.is_some());
    }

    #[test]
    fn aliases() {
        assert!(plan("@daily", 3).error.is_none());
        assert!(plan("@weekly", 3).error.is_none());
    }
}
