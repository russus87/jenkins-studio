<script>
  import { onMount } from "svelte";
  import { app, loadInitial } from "./lib/state.svelte.js";
  import Sidebar from "./components/Sidebar.svelte";
  import Pipelines from "./components/Pipelines.svelte";
  import Cron from "./components/Cron.svelte";
  import Triggers from "./components/Triggers.svelte";
  import Builds from "./components/Builds.svelte";
  import Artifacts from "./components/Artifacts.svelte";
  import Diff from "./components/Diff.svelte";

  onMount(loadInitial);

  const views = {
    pipelines: Pipelines,
    cron: Cron,
    triggers: Triggers,
    builds: Builds,
    artifacts: Artifacts,
    diff: Diff,
  };

  let Current = $derived(views[app.view] ?? Pipelines);
</script>

<div class="shell">
  <Sidebar />
  <main class="content">
    {#key app.view}
      <div class="view fade-in">
        <Current />
      </div>
    {/key}
  </main>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: 84px 1fr;
    height: 100%;
  }
  .content {
    min-width: 0;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
  }
  .view {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
</style>
