<script>
  import { app } from "../lib/state.svelte.js";
  import { diffPipelines } from "../lib/api.js";

  // Indici di sinistra/destra (default: le prime due pipeline).
  let li = $state(0);
  let ri = $state(1);
  let result = $state(null);

  $effect(() => {
    const L = app.pipelines[li];
    const R = app.pipelines[ri];
    if (!L || !R) {
      result = null;
      return;
    }
    diffPipelines(L.name, L.source, R.name, R.source).then((d) => (result = d));
  });

  const sym = { added: "+", removed: "−", changed: "~", same: "=" };
</script>

<header class="head">
  <div>
    <h1>Diff tra pipeline</h1>
    <p class="muted">Confronto strutturale: stage, environment, trigger e agent</p>
  </div>
</header>

<div class="scroll">
  <div class="selectors">
    <label class="sel l">
      <span class="lab">Sinistra</span>
      <select bind:value={li}>
        {#each app.pipelines as p, i}<option value={i}>{p.name}</option>{/each}
      </select>
    </label>
    <div class="vs">vs</div>
    <label class="sel r">
      <span class="lab">Destra</span>
      <select bind:value={ri}>
        {#each app.pipelines as p, i}<option value={i}>{p.name}</option>{/each}
      </select>
    </label>
  </div>

  {#if !result}
    <p class="faint center">Servono almeno due pipeline per confrontarle.</p>
  {:else if li === ri}
    <p class="faint center">Scegli due pipeline diverse.</p>
  {:else}
    <div class="tally">
      <span class="t added">+{result.added} aggiunti</span>
      <span class="t removed">−{result.removed} rimossi</span>
      <span class="t changed">~{result.changed} modificati</span>
    </div>

    <section class="block">
      <h4>Stage</h4>
      <div class="stages">
        {#each result.stages as s}
          <div class="srow {s.kind}">
            <span class="sym">{sym[s.kind]}</span>
            <span class="sname">{s.name}</span>
            {#if s.kind === "changed"}
              <div class="stepdiff">
                <ul class="left">
                  {#each s.left_steps as st}<li class="mono">{st}</li>{/each}
                </ul>
                <ul class="right">
                  {#each s.right_steps as st}<li class="mono">{st}</li>{/each}
                </ul>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </section>

    {#if result.environment.length}
      <section class="block">
        <h4>Environment</h4>
        {#each result.environment as e}
          <div class="lrow {e.kind}">
            <span class="sym">{sym[e.kind]}</span>
            <span class="key mono">{e.label}</span>
            <span class="vals">
              {#if e.left}<span class="old mono">{e.left}</span>{/if}
              {#if e.left && e.right}<span class="arr">→</span>{/if}
              {#if e.right}<span class="new mono">{e.right}</span>{/if}
            </span>
          </div>
        {/each}
      </section>
    {/if}

    {#if result.triggers.length}
      <section class="block">
        <h4>Trigger</h4>
        {#each result.triggers as t}
          <div class="lrow {t.kind}">
            <span class="sym">{sym[t.kind]}</span>
            <span class="key mono">{t.label}</span>
          </div>
        {/each}
      </section>
    {/if}

    {#if result.agent}
      <section class="block">
        <h4>Agent</h4>
        <div class="lrow changed">
          <span class="sym">{sym.changed}</span>
          <span class="vals">
            <span class="old mono">{result.agent.left ?? "—"}</span>
            <span class="arr">→</span>
            <span class="new mono">{result.agent.right ?? "—"}</span>
          </span>
        </div>
      </section>
    {/if}
  {/if}
</div>

<style>
  .head { padding: 26px 30px 14px; }
  h1 { margin: 0 0 4px; font-size: 24px; font-weight: 800; letter-spacing: -0.4px; }
  .head p { margin: 0; font-size: 13px; }
  .scroll { flex: 1; overflow-y: auto; padding: 4px 30px 30px; }
  .center { text-align: center; margin-top: 60px; }

  .selectors {
    display: flex;
    align-items: flex-end;
    gap: 14px;
    margin-bottom: 18px;
  }
  .sel { display: flex; flex-direction: column; gap: 6px; flex: 1; }
  .lab {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    font-weight: 700;
    color: var(--text-faint);
  }
  .sel.l .lab { color: var(--ko); }
  .sel.r .lab { color: var(--ok); }
  select {
    background: var(--panel-strong);
    color: var(--text);
    border: 1px solid var(--stroke);
    border-radius: 9px;
    padding: 10px 12px;
    font-size: 14px;
    font-family: inherit;
    outline: none;
    width: 100%;
  }
  .vs { padding-bottom: 10px; color: var(--text-faint); font-weight: 700; }

  .tally {
    display: flex;
    gap: 10px;
    margin-bottom: 18px;
  }
  .t {
    font-size: 12px;
    font-weight: 700;
    padding: 5px 12px;
    border-radius: 999px;
  }
  .t.added { color: var(--ok); background: rgba(74, 222, 128, 0.1); }
  .t.removed { color: var(--ko); background: rgba(251, 113, 133, 0.1); }
  .t.changed { color: var(--warn); background: rgba(251, 191, 36, 0.1); }

  .block { margin-bottom: 22px; }
  h4 {
    margin: 0 0 10px;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    color: var(--text-dim);
  }
  .stages { display: flex; flex-direction: column; gap: 6px; }
  .srow, .lrow {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 9px 14px;
    border-radius: 9px;
    border: 1px solid var(--stroke-soft);
    background: var(--panel);
    flex-wrap: wrap;
  }
  .sym {
    width: 16px;
    text-align: center;
    font-weight: 800;
    font-family: var(--font-mono);
    flex: none;
  }
  .added { border-left: 3px solid var(--ok); }
  .removed { border-left: 3px solid var(--ko); }
  .changed { border-left: 3px solid var(--warn); }
  .same { opacity: 0.55; border-left: 3px solid var(--stroke); }
  .added .sym { color: var(--ok); }
  .removed .sym { color: var(--ko); }
  .changed .sym { color: var(--warn); }
  .sname { font-weight: 700; font-size: 13.5px; }
  .stepdiff {
    width: 100%;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
    margin-top: 8px;
  }
  .stepdiff ul {
    margin: 0;
    padding: 8px 12px;
    list-style: none;
    border-radius: 8px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .stepdiff .left { background: rgba(251, 113, 133, 0.07); }
  .stepdiff .right { background: rgba(74, 222, 128, 0.07); }
  .stepdiff li { font-size: 11.5px; color: var(--text-dim); }
  .key { font-size: 12.5px; font-weight: 600; }
  .vals { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .old { color: var(--ko); font-size: 12px; }
  .new { color: var(--ok); font-size: 12px; }
  .arr { color: var(--text-faint); }
</style>
