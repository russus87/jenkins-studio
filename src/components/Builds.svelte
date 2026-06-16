<script>
  import { app, selected, fmtDuration, fmtRelative, fmtDateTime } from "../lib/state.svelte.js";
  import { buildHistory } from "../lib/api.js";
  import PipelinePicker from "./PipelinePicker.svelte";

  let builds = $state([]);
  let loading = $state(false);

  // Ricarica la storia quando cambia la pipeline selezionata.
  $effect(() => {
    const p = selected();
    if (!p) {
      builds = [];
      return;
    }
    loading = true;
    buildHistory(p.name, p.source, 30).then((b) => {
      builds = b;
      loading = false;
    });
  });

  let stats = $derived.by(() => {
    const done = builds.filter((b) => b.result !== "running");
    const ok = done.filter((b) => b.result === "success").length;
    const avg = done.length ? done.reduce((a, b) => a + b.duration_ms, 0) / done.length : 0;
    return {
      rate: done.length ? Math.round((ok / done.length) * 100) : 0,
      avg,
      total: builds.length,
    };
  });

  // Apre la build negli Artifact.
  function openArtifacts(n) {
    app.selectedBuild = n;
    app.view = "artifacts";
  }

  // Larghezza percentuale di uno stage nella timeline.
  function pct(stage, total) {
    return total ? (stage.duration_ms / total) * 100 : 0;
  }
</script>

<header class="head">
  <div>
    <h1>Build history</h1>
    <p class="muted">Cronologia delle esecuzioni con timeline per stage</p>
  </div>
</header>

<div class="bar"><PipelinePicker /></div>

<div class="scroll">
  {#if loading}
    <p class="faint center">Caricamento…</p>
  {:else if !builds.length}
    <p class="faint center">Nessuna build.</p>
  {:else}
    <div class="stats">
      <div class="sc">
        <span class="k">Successo</span>
        <span class="v" style="color:var(--ok)">{stats.rate}%</span>
      </div>
      <div class="sc">
        <span class="k">Durata media</span>
        <span class="v">{fmtDuration(stats.avg)}</span>
      </div>
      <div class="sc">
        <span class="k">Build</span>
        <span class="v">{stats.total}</span>
      </div>
      <div class="spark">
        {#each builds.slice().reverse() as b}
          <span class="bar-{b.result}" title="#{b.number} · {b.result}"></span>
        {/each}
      </div>
    </div>

    <div class="list">
      {#each builds as b}
        <div class="build card">
          <div class="num">
            <span class="hash">#{b.number}</span>
            <span class="status {b.result}"><span class="led"></span>{b.result}</span>
          </div>
          <div class="info">
            <div class="line1">
              <span class="cause">{b.cause}</span>
              <span class="commit mono">{b.commit}</span>
            </div>
            <div class="timeline" title="durata totale {fmtDuration(b.duration_ms)}">
              {#each b.stages as s}
                <span
                  class="seg seg-{s.result}"
                  style="width:{pct(s, b.duration_ms)}%"
                  title="{s.name}: {fmtDuration(s.duration_ms)}"
                ></span>
              {/each}
            </div>
          </div>
          <div class="meta">
            <span class="dur">{fmtDuration(b.duration_ms)}</span>
            <span class="ago faint">{fmtRelative(b.started_unix)}</span>
            <span class="abs faint mono">{fmtDateTime(b.started_unix)}</span>
            <button class="lnk" onclick={() => openArtifacts(b.number)}>artifact →</button>
          </div>
        </div>
      {/each}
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

  .stats {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-bottom: 16px;
    flex-wrap: wrap;
  }
  .sc {
    display: flex;
    flex-direction: column;
    gap: 2px;
    background: var(--panel);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-sm);
    padding: 10px 16px;
  }
  .sc .k {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    color: var(--text-faint);
    font-weight: 700;
  }
  .sc .v { font-size: 20px; font-weight: 800; }
  .spark {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 30px;
    flex: 1;
    min-width: 120px;
  }
  .spark span {
    flex: 1;
    border-radius: 2px;
    height: 100%;
    opacity: 0.85;
  }
  .bar-success { background: var(--ok); }
  .bar-failure { background: var(--ko); }
  .bar-unstable { background: var(--warn); }
  .bar-aborted { background: var(--idle); }
  .bar-running { background: var(--run); }

  .list { display: flex; flex-direction: column; gap: 9px; }
  .build {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 13px 18px;
  }
  .num {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 96px;
    flex: none;
  }
  .hash { font-weight: 800; font-size: 15px; }
  .info { flex: 1; min-width: 0; }
  .line1 {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 8px;
  }
  .cause { font-size: 13px; color: var(--text-dim); }
  .commit { font-size: 11.5px; color: var(--text-faint); }
  .timeline {
    display: flex;
    gap: 2px;
    height: 9px;
    border-radius: 5px;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.04);
  }
  .seg { height: 100%; }
  .seg-success { background: var(--ok); }
  .seg-failure { background: var(--ko); }
  .seg-unstable { background: var(--warn); }
  .seg-running { background: var(--run); }
  .meta {
    flex: none;
    width: 150px;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
  }
  .dur { font-size: 14px; font-weight: 700; }
  .ago, .abs { font-size: 11px; }
  .lnk {
    margin-top: 4px;
    border: none;
    background: none;
    color: var(--a2);
    font-size: 12px;
    font-weight: 600;
    padding: 0;
  }
  .lnk:hover { text-decoration: underline; }
</style>
