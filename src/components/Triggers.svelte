<script>
  import { app, fmtRelative, fmtDateTime } from "../lib/state.svelte.js";
  import { cronPlan } from "../lib/api.js";

  // Etichette e colori per tipo di trigger.
  const meta = {
    cron: { label: "Cron", color: "var(--a1)", icon: "M12 7v5l3 2 M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z" },
    pollscm: { label: "Poll SCM", color: "var(--a2)", icon: "M21 12a9 9 0 1 1-3-6.7 M21 4v5h-5" },
    upstream: { label: "Upstream", color: "var(--a3)", icon: "M12 19V5 M5 12l7-7 7 7" },
    scmpush: { label: "SCM push", color: "var(--ok)", icon: "M6 3v12 M18 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6Z M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z M18 9c0 6-12 2-12 6" },
    other: { label: "Altro", color: "var(--idle)", icon: "M12 8v4 M12 16h.01 M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z" },
  };

  // Appiattisce tutti i trigger di tutte le pipeline.
  let rows = $derived(
    app.pipelines.flatMap((p) =>
      p.triggers.map((t) => ({ pipeline: p.name, ...t })),
    ),
  );

  // Conteggio per tipo.
  let counts = $derived.by(() => {
    const c = {};
    for (const r of rows) c[r.kind] = (c[r.kind] ?? 0) + 1;
    return c;
  });

  // Prossima esecuzione per i trigger cron (calcolata dal backend).
  let nextRuns = $state({});
  $effect(() => {
    const crons = rows.filter((r) => r.kind === "cron");
    for (const r of crons) {
      const key = r.expr;
      if (nextRuns[key] !== undefined) continue;
      nextRuns[key] = null;
      cronPlan(r.expr, 1).then((p) => {
        nextRuns = { ...nextRuns, [key]: p.error ? "—" : p.next[0] ?? null };
      });
    }
  });
</script>

<header class="head">
  <div>
    <h1>Trigger explorer</h1>
    <p class="muted">Tutto cio' che puo' avviare le tue pipeline, in un colpo d'occhio</p>
  </div>
</header>

<div class="scroll">
  <div class="legend">
    {#each Object.entries(meta) as [k, m]}
      {#if counts[k]}
        <div class="leg" style="--c:{m.color}">
          <span class="led"></span>
          <span class="lname">{m.label}</span>
          <span class="lcount">{counts[k]}</span>
        </div>
      {/if}
    {/each}
  </div>

  {#if !rows.length}
    <p class="faint center">Nessun trigger dichiarato nelle pipeline caricate.</p>
  {:else}
    <div class="list">
      {#each rows as r}
        {@const m = meta[r.kind] ?? meta.other}
        <div class="trow card" style="--c:{m.color}">
          <div class="ico">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">
              <path d={m.icon} />
            </svg>
          </div>
          <div class="main">
            <div class="top">
              <span class="kind">{m.label}</span>
              <span class="pipe">{r.pipeline}</span>
            </div>
            <code class="raw mono">{r.raw}</code>
          </div>
          <div class="right">
            {#if r.kind === "cron"}
              {#if nextRuns[r.expr] === null || nextRuns[r.expr] === undefined}
                <span class="faint small">…</span>
              {:else if nextRuns[r.expr] === "—"}
                <span class="faint small">non valido</span>
              {:else}
                <span class="nextrel">{fmtRelative(nextRuns[r.expr])}</span>
                <span class="nextabs mono">{fmtDateTime(nextRuns[r.expr])}</span>
              {/if}
            {:else if r.kind === "pollscm"}
              <span class="faint small">polling: {r.expr}</span>
            {:else if r.expr}
              <span class="faint small">{r.expr}</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .head {
    padding: 26px 30px 14px;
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
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 4px 30px 30px;
  }
  .legend {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    margin-bottom: 18px;
  }
  .leg {
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--panel);
    border: 1px solid var(--stroke);
    border-radius: 999px;
    padding: 6px 13px;
    font-size: 12px;
  }
  .leg .led {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--c);
    box-shadow: 0 0 8px var(--c);
  }
  .lname {
    font-weight: 600;
  }
  .lcount {
    color: var(--text-faint);
    font-weight: 700;
  }
  .center {
    text-align: center;
    margin-top: 60px;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .trow {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 13px 16px;
  }
  .ico {
    width: 38px;
    height: 38px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 11px;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 14%, transparent);
  }
  .ico svg {
    width: 20px;
    height: 20px;
  }
  .main {
    flex: 1;
    min-width: 0;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 5px;
  }
  .kind {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.3px;
    color: var(--c);
  }
  .pipe {
    font-size: 12px;
    color: var(--text-faint);
  }
  .raw {
    font-size: 12.5px;
    color: var(--text-dim);
    word-break: break-all;
  }
  .right {
    flex: none;
    text-align: right;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nextrel {
    font-size: 13px;
    font-weight: 700;
    color: var(--text);
  }
  .nextabs {
    font-size: 11px;
    color: var(--text-faint);
  }
  .small {
    font-size: 12px;
  }
</style>
