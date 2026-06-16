<script>
  // Riga di "pillole" per scegliere la pipeline attiva, + bottone per aprire un
  // Jenkinsfile dal disco. Condiviso da tutte le viste che lavorano su UNA pipeline.
  import { app, selectPipeline, addFromDisk } from "../lib/state.svelte.js";
  import { open } from "@tauri-apps/plugin-dialog";

  let { compact = false } = $props();
  let error = $state(null);

  async function pick() {
    error = null;
    try {
      const path = await open({
        multiple: false,
        filters: [{ name: "Jenkinsfile", extensions: ["", "Jenkinsfile", "groovy", "txt"] }],
      });
      if (path) await addFromDisk(path);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<div class="picker" class:compact>
  <div class="pills">
    {#each app.pipelines as p, i (p.name + i)}
      <button class="pill" class:active={app.selectedIndex === i} onclick={() => selectPipeline(i)}>
        {#if p.path}<span class="disk">▸</span>{/if}
        {p.name}
      </button>
    {/each}
  </div>
  <button class="btn open" onclick={pick} title="Apri un Jenkinsfile dal disco">
    <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.8">
      <path d="M12 5v14M5 12h14" stroke-linecap="round" />
    </svg>
    Apri
  </button>
</div>
{#if error}<p class="err">{error}</p>{/if}

<style>
  .picker {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .pills {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    flex: 1;
    min-width: 0;
  }
  .pill {
    border: 1px solid var(--stroke);
    background: var(--panel);
    color: var(--text-dim);
    padding: 7px 13px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 600;
    transition: all 0.15s ease;
  }
  .pill:hover {
    color: var(--text);
    border-color: rgba(255, 255, 255, 0.2);
  }
  .pill.active {
    color: #08101a;
    background: var(--accent);
    border-color: transparent;
  }
  .disk {
    opacity: 0.7;
    margin-right: 2px;
  }
  .open {
    flex: none;
  }
  .err {
    margin: 8px 0 0;
    color: var(--ko);
    font-size: 12px;
  }
</style>
