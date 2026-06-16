<script>
  import { cronPlan } from "../lib/api.js";
  import { app, selected, fmtDateTime, fmtRelative } from "../lib/state.svelte.js";

  let expr = $state("H/15 * * * *");
  let plan = $state(null);
  let pending = $state(false);

  const presets = [
    { label: "Ogni 15 min", v: "H/15 * * * *" },
    { label: "Ogni ora", v: "H * * * *" },
    { label: "Notturno", v: "H H(0-5) * * *" },
    { label: "Feriali 9:00", v: "0 9 * * 1-5" },
    { label: "Settimanale", v: "@weekly" },
    { label: "Lun/Mer/Ven", v: "0 8 * * 1,3,5" },
  ];

  const days = ["Lun", "Mar", "Mer", "Gio", "Ven", "Sab", "Dom"];
  const fieldNames = ["minuto", "ora", "giorno mese", "mese", "giorno sett."];

  // Ricalcola (con piccolo debounce) ogni volta che cambia l'espressione.
  let timer;
  $effect(() => {
    const e = expr;
    pending = true;
    clearTimeout(timer);
    timer = setTimeout(async () => {
      plan = await cronPlan(e, 8);
      pending = false;
    }, 120);
  });

  // Trigger cron presenti nella pipeline selezionata (scorciatoia).
  let pipeCrons = $derived(
    (selected()?.triggers ?? []).filter((t) => t.kind === "cron").map((t) => t.expr),
  );

  function heatColor(v, max) {
    if (!v || !max) return "transparent";
    const t = 0.18 + 0.82 * (v / max);
    return `color-mix(in srgb, var(--a1) ${Math.round(t * 100)}%, transparent)`;
  }
</script>

<header class="head">
  <div>
    <h1>Cron visualizer</h1>
    <p class="muted">Sintassi Jenkins — supporta il simbolo <span class="mono">H</span>, range, step, liste e alias</p>
  </div>
</header>

<div class="scroll">
  <div class="inputrow card">
    <span class="dollar mono">cron</span>
    <input class="mono" bind:value={expr} spellcheck="false" placeholder="H/15 * * * *" />
    {#if pending}<span class="spin"></span>{/if}
  </div>

  <div class="presets">
    {#each presets as p}
      <button class="preset" onclick={() => (expr = p.v)}>{p.label}</button>
    {/each}
    {#each pipeCrons as c}
      <button class="preset from" onclick={() => (expr = c)} title="Dalla pipeline {selected()?.name}">
        ⫶ {c}
      </button>
    {/each}
  </div>

  {#if plan}
    {#if plan.error}
      <div class="errbox card">
        <strong>Espressione non valida</strong>
        <p class="mono">{plan.error}</p>
      </div>
    {:else}
      <div class="fields">
        {#each plan.fields as f, i}
          <div class="field">
            <span class="fn">{fieldNames[i]}</span>
            <span class="fv mono">{f}</span>
          </div>
        {/each}
      </div>

      <p class="desc">{plan.description}</p>

      <div class="grid2">
        <div class="card panel">
          <h4>Prossime esecuzioni</h4>
          <ul class="next">
            {#each plan.next as ts}
              <li>
                <span class="mono when">{fmtDateTime(ts)}</span>
                <span class="rel">{fmtRelative(ts)}</span>
              </li>
            {/each}
            {#if !plan.next.length}<li class="faint">Nessuna esecuzione nel prossimo anno.</li>{/if}
          </ul>
        </div>

        <div class="card panel">
          <div class="hh">
            <h4>Carico settimanale</h4>
            <span class="faint">{plan.per_week} esecuzioni / 7 giorni</span>
          </div>
          <div class="heat">
            <div class="hours">
              <span></span>
              {#each Array(24) as _, h}
                <span class="hour">{h % 6 === 0 ? h : ""}</span>
              {/each}
            </div>
            {#each days as d, di}
              <div class="hrow">
                <span class="dlabel">{d}</span>
                {#each Array(24) as _, h}
                  {@const v = plan.weekly[di * 24 + h]}
                  <span
                    class="cell"
                    style="background:{heatColor(v, plan.weekly_max)}"
                    title="{d} {String(h).padStart(2, '0')}:00 — {v} esecuzioni"
                  ></span>
                {/each}
              </div>
            {/each}
          </div>
        </div>
      </div>
    {/if}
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
  .inputrow {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 4px 16px;
  }
  .dollar {
    color: var(--a2);
    font-size: 13px;
    font-weight: 700;
  }
  .inputrow input {
    flex: 1;
    border: none;
    background: transparent;
    color: var(--text);
    outline: none;
    font-size: 17px;
    padding: 14px 0;
    letter-spacing: 1px;
  }
  .spin {
    width: 14px;
    height: 14px;
    border: 2px solid var(--stroke);
    border-top-color: var(--a2);
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }
  @keyframes spin {
    to { transform: rotate(360deg); }
  }
  .presets {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    margin: 14px 0 18px;
  }
  .preset {
    border: 1px solid var(--stroke);
    background: var(--panel);
    color: var(--text-dim);
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
  }
  .preset:hover {
    color: var(--text);
    border-color: rgba(255, 255, 255, 0.2);
  }
  .preset.from {
    color: var(--a2);
    border-color: rgba(34, 211, 238, 0.3);
    font-family: var(--font-mono);
  }
  .fields {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 10px;
    margin-bottom: 14px;
  }
  .field {
    background: var(--panel);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-sm);
    padding: 10px 12px;
    text-align: center;
  }
  .fn {
    display: block;
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    color: var(--text-faint);
    font-weight: 700;
    margin-bottom: 4px;
  }
  .fv {
    font-size: 15px;
    font-weight: 700;
    color: var(--a1);
  }
  .desc {
    margin: 0 0 20px;
    font-size: 14px;
    color: var(--text-dim);
  }
  .grid2 {
    display: grid;
    grid-template-columns: minmax(240px, 0.8fr) 1.2fr;
    gap: 16px;
  }
  .panel {
    padding: 16px 18px;
  }
  h4 {
    margin: 0 0 12px;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.4px;
    color: var(--text-dim);
  }
  .hh {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: 12px;
  }
  .hh h4 { margin: 0; }
  .hh .faint { font-size: 11.5px; }
  .next {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .next li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 7px 11px;
    background: var(--panel);
    border-radius: 9px;
    border: 1px solid var(--stroke-soft);
  }
  .next .when {
    font-size: 13px;
  }
  .next .rel {
    font-size: 11.5px;
    color: var(--text-faint);
  }
  .heat {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .hours,
  .hrow {
    display: grid;
    grid-template-columns: 34px repeat(24, 1fr);
    gap: 3px;
    align-items: center;
  }
  .hour {
    font-size: 9px;
    color: var(--text-faint);
    text-align: center;
  }
  .dlabel {
    font-size: 10.5px;
    color: var(--text-faint);
    font-weight: 600;
  }
  .cell {
    aspect-ratio: 1;
    border-radius: 3px;
    border: 1px solid var(--stroke-soft);
    min-height: 14px;
  }
  .errbox {
    padding: 16px 18px;
    border-color: rgba(251, 113, 133, 0.3);
  }
  .errbox strong {
    color: var(--ko);
  }
  .errbox p {
    margin: 6px 0 0;
    font-size: 12.5px;
    color: var(--text-dim);
  }
</style>
