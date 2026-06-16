<script>
  // Disegna il grafo degli stage di una pipeline: una colonna per stage di primo
  // livello; gli stage 'parallel' diventano piu' nodi impilati nella stessa colonna,
  // con un'etichetta di gruppo. Cliccando un nodo si vedono i suoi passi sotto.
  let { pipeline } = $props();

  // Trasforma gli stage in colonne per il rendering.
  let columns = $derived(
    pipeline.stages.map((s) =>
      s.parallel.length
        ? { group: s.name, parallel: true, nodes: s.parallel }
        : { group: null, parallel: false, nodes: [s] },
    ),
  );

  let sel = $state({ c: 0, n: 0 });
  // Reimposta la selezione quando cambia pipeline.
  $effect(() => {
    pipeline;
    sel = { c: 0, n: 0 };
  });

  let current = $derived(columns[sel.c]?.nodes[sel.n] ?? null);
</script>

<div class="wrap">
  <div class="canvas">
    {#each columns as col, ci}
      <div class="col">
        {#if col.parallel}
          <div class="grouptag">⫶ {col.group}</div>
        {/if}
        <div class="nodes">
          {#each col.nodes as node, ni}
            <button
              class="node"
              class:active={sel.c === ci && sel.n === ni}
              onclick={() => (sel = { c: ci, n: ni })}
            >
              <span class="nname">{node.name}</span>
              <span class="meta">
                {node.steps.length} {node.steps.length === 1 ? "passo" : "passi"}
                {#if node.when}<span class="cond" title={node.when}>when</span>{/if}
                {#if node.agent}<span class="ag" title={node.agent}>agent</span>{/if}
              </span>
            </button>
          {/each}
        </div>
      </div>
      {#if ci < columns.length - 1}
        <div class="arrow">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M5 12h14M13 6l6 6-6 6" />
          </svg>
        </div>
      {/if}
    {/each}
  </div>

  {#if current}
    <div class="detail card">
      <div class="dhead">
        <h3>{current.name}</h3>
        <div class="tags">
          {#if current.agent}<span class="chip">agent: {current.agent}</span>{/if}
          {#if current.when}<span class="chip when">when {current.when}</span>{/if}
        </div>
      </div>
      {#if current.steps.length}
        <ol class="steps">
          {#each current.steps as step}
            <li class="mono">{step}</li>
          {/each}
        </ol>
      {:else}
        <p class="faint">Nessun passo dichiarato in questo stage.</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .wrap {
    display: flex;
    flex-direction: column;
    gap: 18px;
    min-height: 0;
  }
  .canvas {
    display: flex;
    align-items: center;
    gap: 4px;
    overflow-x: auto;
    padding: 10px 4px 18px;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex: none;
  }
  .grouptag {
    font-size: 11px;
    font-weight: 700;
    color: var(--a2);
    letter-spacing: 0.4px;
    padding-left: 4px;
  }
  .nodes {
    display: flex;
    flex-direction: column;
    gap: 10px;
    justify-content: center;
  }
  .node {
    text-align: left;
    min-width: 150px;
    max-width: 210px;
    border: 1px solid var(--stroke);
    background: var(--panel-strong);
    border-radius: var(--radius-sm);
    padding: 13px 15px;
    display: flex;
    flex-direction: column;
    gap: 7px;
    transition: transform 0.12s ease, border-color 0.15s ease, box-shadow 0.15s ease;
  }
  .node:hover {
    transform: translateY(-2px);
    border-color: rgba(255, 255, 255, 0.2);
  }
  .node.active {
    border-color: transparent;
    box-shadow: 0 0 0 2px var(--a1), var(--shadow);
    background: linear-gradient(180deg, rgba(124, 92, 255, 0.16), var(--panel-strong));
  }
  .nname {
    font-weight: 700;
    font-size: 14px;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-faint);
  }
  .cond,
  .ag {
    font-size: 9.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.3px;
    padding: 1px 6px;
    border-radius: 999px;
    border: 1px solid var(--stroke);
    color: var(--text-dim);
  }
  .cond { color: var(--warn); border-color: rgba(251, 191, 36, 0.3); }
  .arrow {
    color: var(--text-faint);
    flex: none;
    padding: 0 2px;
  }
  .arrow svg {
    width: 26px;
    height: 26px;
  }
  .detail {
    padding: 18px 20px;
  }
  .dhead {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 12px;
    flex-wrap: wrap;
  }
  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 800;
  }
  .tags {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .chip.when { color: var(--warn); }
  .steps {
    margin: 0;
    padding-left: 22px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .steps li {
    font-size: 12.5px;
    color: var(--text-dim);
    line-height: 1.5;
  }
</style>
