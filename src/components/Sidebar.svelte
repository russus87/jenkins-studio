<script>
  import { app } from "../lib/state.svelte.js";

  // Voci di navigazione: id, etichetta e path dell'icona (SVG 24x24, stroke).
  const items = [
    { id: "pipelines", label: "Pipeline", icon: "M4 7h6 M14 7h6 M4 12h16 M4 17h6 M14 17h6" },
    { id: "cron", label: "Cron", icon: "M12 7v5l3 2 M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18Z" },
    { id: "triggers", label: "Trigger", icon: "M13 2 4 14h6l-1 8 9-12h-6l1-8Z" },
    { id: "builds", label: "Build", icon: "M3 5h18v4H3z M3 11h18v4H3z M3 17h18v3H3z" },
    { id: "artifacts", label: "Artifact", icon: "M21 8 12 3 3 8v8l9 5 9-5V8Z M3 8l9 5 9-5 M12 13v9" },
    { id: "diff", label: "Diff", icon: "M9 3v18 M5 7h8 M5 11h8 M15 3v18 M19 13h-8 M19 17h-8" },
  ];
</script>

<aside class="rail">
  <div class="brand" title="Jenkins Studio">
    <span class="mark">J</span>
  </div>

  <nav>
    {#each items as it}
      <button
        class="navbtn"
        class:active={app.view === it.id}
        onclick={() => (app.view = it.id)}
        title={it.label}
      >
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
             stroke-linecap="round" stroke-linejoin="round">
          <path d={it.icon} />
        </svg>
        <span>{it.label}</span>
      </button>
    {/each}
  </nav>

  <div class="now" title="{app.pipelines.length} pipeline">
    <div class="dot"></div>
  </div>
</aside>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 16px 8px;
    border-right: 1px solid var(--stroke-soft);
    background: rgba(0, 0, 0, 0.18);
  }
  .brand {
    margin-bottom: 14px;
  }
  .mark {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 13px;
    font-weight: 800;
    font-size: 22px;
    color: #08101a;
    background: var(--accent);
    box-shadow: 0 8px 22px -8px rgba(124, 92, 255, 0.8);
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
    width: 100%;
  }
  .navbtn {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    width: 100%;
    padding: 10px 4px;
    border: none;
    background: transparent;
    color: var(--text-faint);
    border-radius: 13px;
    font-size: 10.5px;
    font-weight: 600;
    transition: color 0.15s ease, background 0.15s ease;
  }
  .navbtn svg {
    width: 22px;
    height: 22px;
  }
  .navbtn:hover {
    color: var(--text-dim);
    background: var(--panel);
  }
  .navbtn.active {
    color: var(--text);
    background: var(--panel-strong);
  }
  .navbtn.active svg {
    color: var(--a2);
  }
  .now {
    margin-top: auto;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 4px rgba(124, 92, 255, 0.15);
  }
</style>
