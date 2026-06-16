# Jenkins Studio

IDE desktop **visuale** per pipeline Jenkins. Apri un `Jenkinsfile` declarative e
ottieni subito il grafo degli stage, il calendario dei cron, l'elenco dei trigger,
la cronologia delle build, il browser degli artifact e il diff tra due pipeline —
**senza dover collegare un server**: l'app parte con pipeline d'esempio e una
cronologia simulata in modo deterministico.

Stesso stack e stessa impostazione di [GlyphBox](https://github.com/russus87/glyphbox):
**Rust + Tauri 2 + Svelte 5**, con un workspace Cargo diviso in `core` (Rust puro,
testabile, niente Tauri) e `src-tauri` (l'app desktop).

## Funzioni

| Vista | Cosa fa |
|-------|---------|
| **Pipeline visuali** | Grafo degli stage ricavato dal Jenkinsfile, con rami `parallel`, `when`, `agent` e passi. |
| **Cron visualizer** | Motore cron in **sintassi Jenkins** (simbolo `H`, range, step, liste, alias `@daily`…): prossime esecuzioni + heatmap settimanale. |
| **Trigger explorer** | Tutti i trigger (`cron`, `pollSCM`, `upstream`, push SCM) di tutte le pipeline, con il prossimo avvio. |
| **Build history** | Cronologia con esito, durata e timeline per stage; tasso di successo e durata media. |
| **Artifact browser** | Albero di cartelle/file degli artefatti archiviati da una build. |
| **Diff tra pipeline** | Confronto **strutturale**: stage aggiunti/rimossi/modificati, environment, trigger, agent. |

## Architettura

```
core/         logica pura in Rust (con test)
  pipeline.rs   parser dei Jenkinsfile declarative
  cron.rs       motore cron sintassi Jenkins (simbolo H deterministico)
  triggers.rs   estrazione/classificazione trigger
  diff.rs       diff strutturale tra pipeline
  history.rs    simulatore deterministico di build + artifact
  samples/      Jenkinsfile d'esempio incorporati
src-tauri/    backend Tauri: sottili comandi che chiamano il core
src/          frontend Svelte 5 (runes), tema scuro a gradiente
```

Il `core` non dipende da Tauri: la stessa logica si potrebbe usare da una CLI o
da un server. I test girano con `cargo test -p jenkins-studio-core`.

## Sviluppo

```sh
npm install
npm run tauri dev      # avvia l'app in modalita' sviluppo
cargo test -p jenkins-studio-core
```

## Release

I pacchetti per **macOS (Apple Silicon)**, **Linux** (.deb/.rpm/.AppImage),
**Windows** (.exe/.msi) e **Arch** (.pkg.tar.zst) vengono costruiti dalla CI al
push di un tag:

```sh
git tag v0.1.0 && git push origin v0.1.0
```

## Prossimi passi (Fase 2)

- **Connettore Jenkins reale** (REST API): crumb CSRF + API token per sostituire il
  simulatore con build, artifact e stage reali. L'interfaccia dei comandi resta
  identica, cambia solo la sorgente dei dati in `src-tauri`.
- Editor del Jenkinsfile con anteprima del grafo in tempo reale.
- Esportazione del grafo come SVG/PNG.

## Licenza

MIT
