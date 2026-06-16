<script>
  import { app, selected } from "../lib/state.svelte.js";
  import PipelinePicker from "./PipelinePicker.svelte";
  import PipelineGraph from "./PipelineGraph.svelte";

  let p = $derived(selected());

  // Conta gli stage foglia (i rami paralleli contano singolarmente).
  function leafCount(pipe) {
    let n = 0;
    for (const s of pipe.stages) n += s.parallel.length || 1;
    return n;
  }
</script>

<header class="head">
  <div>
    <h1>Pipeline visuali</h1>
    <p class="muted">Il grafo degli stage ricavato dal Jenkinsfile declarative</p>
  </div>
</header>

<div class="bar">
  <PipelinePicker />
</div>

<div class="scroll">
  {#if app.loading}
    <p class="faint center">Caricamento pipeline…</p>
  {:else if !p}
    <p class="faint center">Nessuna pipeline. Premi “Apri” per caricare un Jenkinsfile.</p>
  {:else}
    <div class="summary">
      <div class="stat">
        <span class="k">Stage</span><span class="v">{leafCount(p)}</span>
      </div>
      <div class="stat">
        <span class="k">Trigger</span><span class="v">{p.triggers.length}</span>
      </div>
      <div class="stat">
        <span class="k">Env</span><span class="v">{p.environment.length}</span>
      </div>
      <div class="stat">
        <span class="k">Parametri</span><span class="v">{p.parameters.length}</span>
      </div>
      <div class="stat wide">
        <span class="k">Agent</span><span class="v mono small">{p.agent ?? "—"}</span>
      </div>
      {#if p.post.length}
        <div class="stat wide">
          <span class="k">Post</span>
          <span class="v"><span class="postchips">{#each p.post as c}<span class="chip">{c}</span>{/each}</span></span>
        </div>
      {/if}
    </div>

    <PipelineGraph pipeline={p} />

    {#if p.environment.length}
      <div class="env card">
        <h4>Environment</h4>
        <div class="kv">
          {#each p.environment as e}
            <div class="row"><span class="mono key">{e.key}</span><span class="mono val">{e.value}</span></div>
          {/each}
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .head {
    padding: 26px 30px 12px;
  }
  h1 {
    margin: 0 0 4px;
    font-size: 24px;
    font-weight: 800;
    letter-spacing: -0.4px;
  }
  .head p {
    margin: 0;
    font-size: 13px;
  }
  .bar {
    padding: 0 30px 14px;
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 6px 30px 30px;
  }
  .center {
    text-align: center;
    margin-top: 60px;
  }
  .summary {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
    margin-bottom: 14px;
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: 3px;
    background: var(--panel);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-sm);
    padding: 10px 14px;
    min-width: 84px;
  }
  .stat.wide {
    min-width: 160px;
  }
  .stat .k {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    color: var(--text-faint);
    font-weight: 700;
  }
  .stat .v {
    font-size: 20px;
    font-weight: 800;
  }
  .stat .v.small {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-dim);
  }
  .postchips {
    display: flex;
    gap: 5px;
    flex-wrap: wrap;
  }
  .env {
    margin-top: 18px;
    padding: 16px 20px;
  }
  h4 {
    margin: 0 0 12px;
    font-size: 13px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    color: var(--text-dim);
  }
  .kv {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 8px;
  }
  .row {
    display: flex;
    gap: 8px;
    font-size: 12.5px;
  }
  .key {
    color: var(--a2);
  }
  .val {
    color: var(--text-dim);
  }
</style>
