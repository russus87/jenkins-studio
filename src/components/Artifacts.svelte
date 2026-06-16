<script>
  import { app, selected, fmtBytes } from "../lib/state.svelte.js";
  import { buildHistory, listArtifacts } from "../lib/api.js";
  import PipelinePicker from "./PipelinePicker.svelte";

  let builds = $state([]);
  let artifacts = $state([]);
  let buildNo = $state(null);

  // Elenco build per il selettore (numeri).
  $effect(() => {
    const p = selected();
    if (!p) return;
    buildHistory(p.name, p.source, 30).then((b) => {
      builds = b;
      // Build scelta: quella richiesta dalla vista Build, altrimenti la piu' recente.
      if (app.selectedBuild && b.some((x) => x.number === app.selectedBuild)) {
        buildNo = app.selectedBuild;
      } else {
        buildNo = b[0]?.number ?? null;
      }
      app.selectedBuild = null;
    });
  });

  // Carica gli artifact della build scelta.
  $effect(() => {
    const p = selected();
    if (!p || buildNo == null) {
      artifacts = [];
      return;
    }
    listArtifacts(p.name, p.source, buildNo).then((a) => (artifacts = a));
  });

  let totalSize = $derived(artifacts.reduce((a, x) => a + x.size, 0));

  // Costruisce un albero cartelle/file dai percorsi piatti.
  let tree = $derived.by(() => {
    const root = { name: "", dirs: new Map(), files: [] };
    for (const a of artifacts) {
      const parts = a.path.split("/");
      let node = root;
      for (let i = 0; i < parts.length - 1; i++) {
        const d = parts[i];
        if (!node.dirs.has(d)) node.dirs.set(d, { name: d, dirs: new Map(), files: [] });
        node = node.dirs.get(d);
      }
      node.files.push({ name: parts[parts.length - 1], size: a.size, path: a.path });
    }
    return root;
  });

  // Estensione -> tipo, per l'icona/colore.
  function ext(name) {
    const m = name.match(/\.([a-z0-9]+)$/i);
    return m ? m[1].toLowerCase() : "";
  }
</script>

<header class="head">
  <div>
    <h1>Artifact browser</h1>
    <p class="muted">Sfoglia gli artefatti archiviati da una build</p>
  </div>
</header>

<div class="bar"><PipelinePicker /></div>

<div class="scroll">
  {#if !builds.length}
    <p class="faint center">Nessuna build.</p>
  {:else}
    <div class="toolbar">
      <label class="sel">
        Build
        <select bind:value={buildNo}>
          {#each builds as b}
            <option value={b.number}>#{b.number} · {b.result}</option>
          {/each}
        </select>
      </label>
      <span class="faint">{artifacts.length} file · {fmtBytes(totalSize)}</span>
    </div>

    <div class="browser card">
      {#snippet folder(node, depth)}
        {#each [...node.dirs.values()] as dir}
          <div class="dir" style="padding-left:{depth * 18 + 14}px">
            <svg class="fi" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7">
              <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
            </svg>
            <span class="dname">{dir.name}</span>
          </div>
          {@render folder(dir, depth + 1)}
        {/each}
        {#each node.files as f}
          <div class="file" style="padding-left:{depth * 18 + 14}px">
            <span class="badge e-{ext(f.name)}">{ext(f.name) || "·"}</span>
            <span class="fname">{f.name}</span>
            <span class="fsize faint mono">{fmtBytes(f.size)}</span>
          </div>
        {/each}
      {/snippet}

      {@render folder(tree, 0)}
    </div>
  {/if}
</div>

<style>
  .head { padding: 26px 30px 12px; }
  h1 { margin: 0 0 4px; font-size: 24px; font-weight: 800; letter-spacing: -0.4px; }
  .head p { margin: 0; font-size: 13px; }
  .bar { padding: 0 30px 14px; }
  .scroll { flex: 1; overflow-y: auto; padding: 4px 30px 30px; }
  .center { text-align: center; margin-top: 60px; }

  .toolbar {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-bottom: 14px;
  }
  .sel {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--text-faint);
    text-transform: uppercase;
    letter-spacing: 0.3px;
    font-weight: 700;
  }
  select {
    background: var(--panel-strong);
    color: var(--text);
    border: 1px solid var(--stroke);
    border-radius: 9px;
    padding: 7px 11px;
    font-size: 13px;
    font-family: inherit;
    outline: none;
  }
  .browser {
    padding: 10px 6px;
  }
  .dir, .file {
    display: flex;
    align-items: center;
    gap: 10px;
    padding-top: 7px;
    padding-bottom: 7px;
    padding-right: 14px;
    border-radius: 8px;
  }
  .file:hover { background: var(--panel); }
  .fi { width: 17px; height: 17px; color: var(--a2); flex: none; }
  .dname { font-weight: 700; font-size: 13px; }
  .badge {
    flex: none;
    width: 34px;
    text-align: center;
    font-size: 9.5px;
    font-weight: 800;
    text-transform: uppercase;
    padding: 3px 0;
    border-radius: 6px;
    background: var(--panel-strong);
    border: 1px solid var(--stroke);
    color: var(--text-faint);
  }
  .e-zip, .e-gz, .e-tar { color: var(--warn); border-color: rgba(251, 191, 36, 0.3); }
  .e-json, .e-xml { color: var(--a2); border-color: rgba(34, 211, 238, 0.3); }
  .e-js, .e-map { color: var(--a1); border-color: rgba(124, 92, 255, 0.3); }
  .e-log { color: var(--idle); }
  .fname { flex: 1; font-size: 13px; min-width: 0; }
  .fsize { font-size: 11.5px; flex: none; }
</style>
