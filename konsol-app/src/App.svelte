<script lang="ts">
  import { onMount, tick } from "svelte";
  import HarnessPanel from "./components/HarnessPanel.svelte";
  import SettingsDialog from "./components/SettingsDialog.svelte";
  import Sidebar from "./components/Sidebar.svelte";
  import Splash from "./components/Splash.svelte";
  import Dashboard from "./components/Dashboard.svelte";
  import PermissionCard from "./components/PermissionCard.svelte";
  import ToolsPanel from "./components/ToolsPanel.svelte";
  import NotebookPage from "./components/NotebookPage.svelte";
  import { startScheduler } from "./lib/automations.svelte";
  import Welcome from "./components/Welcome.svelte";
  import DashboardPage from "./components/DashboardPage.svelte";
  import CalendarPage from "./components/CalendarPage.svelte";
  import ProjectsPage from "./components/ProjectsPage.svelte";
  import AutomationsPage from "./components/AutomationsPage.svelte";
  import SubagentsPage from "./components/SubagentsPage.svelte";
  import Topbar from "./components/Topbar.svelte";
  import ResizeHandles from "./components/ResizeHandles.svelte";
  import Workspace from "./components/Workspace.svelte";
  import Panes from "./components/Panes.svelte";
  import Preview from "./components/Preview.svelte";
  import ContextMenu from "./components/ContextMenu.svelte";
  import { paneState } from "./lib/panes.svelte";
  import { addHistoryThreads, consoleState, initConsole, setArea, toggleTheme } from "./lib/store.svelte";
  import { readHistoryFile } from "./lib/backend";

  let resizeEnabled = $state(false);
  let modelSearchInput: HTMLInputElement | null = $state(null);
  const split = $derived(consoleState.area === "chat" && paneState.tree !== null);


  onMount(() => {
    void initConsole();
    startScheduler();
    void readHistoryFile().then((raw) => addHistoryThreads(raw));

    const onKeydown = async (event: KeyboardEvent) => {
      if (event.ctrlKey && !event.shiftKey && !event.altKey) {
        if (event.key === "1") {
          event.preventDefault();
          setArea("chat");
        } else if (event.key === "2") {
          event.preventDefault();
          setArea("work");
        } else if (event.key.toLowerCase() === "k") {
          event.preventDefault();
          consoleState.modelMenuOpen = true;
          await tick();
          modelSearchInput?.focus();
        }
      } else if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === "l") {
        event.preventDefault();
        toggleTheme();
      } else if (event.key === "Escape") {
        if (consoleState.dashboardOpen) {
          consoleState.dashboardOpen = false;
        } else if (consoleState.view !== "console") {
          event.preventDefault();
          consoleState.view = "console";
        } else if (consoleState.settingsOpen) {
          event.preventDefault();
          consoleState.settingsOpen = false;
        } else if (consoleState.modelMenuOpen) {
          event.preventDefault();
          consoleState.modelMenuOpen = false;
        }
      }
    };

    window.addEventListener("keydown", onKeydown);
    return () => {
      window.removeEventListener("keydown", onKeydown);
    };
  });
</script>

<svelte:window ondragover={(e) => e.preventDefault()} ondrop={(e) => e.preventDefault()} />

<ResizeHandles bind:enabled={resizeEnabled} />
<Topbar reserveWindowEdges={resizeEnabled} />

<main
  class="console"
  style="--sbw: {consoleState.sidebarWidth}px; --tbw: {consoleState.traceWidth}px; --shift: {((consoleState.traceOpen ? consoleState.traceWidth : 0) - (consoleState.sidebarOpen ? consoleState.sidebarWidth : 56)) / 2}px; --shift-abs: {Math.abs(((consoleState.traceOpen ? consoleState.traceWidth : 0) - (consoleState.sidebarOpen ? consoleState.sidebarWidth : 56)) / 2)}px"
  class:hide-sidebar={!consoleState.sidebarOpen}
  class:hide-trace={!consoleState.traceOpen || consoleState.view !== "console" || split}
>
  <Sidebar />
  {#if consoleState.view === "dashboard"}
    <div class="inapp"><DashboardPage /></div>
  {:else if consoleState.view === "calendar"}
    <div class="inapp"><CalendarPage /></div>
  {:else if consoleState.view === "projects"}
    <div class="inapp"><ProjectsPage /></div>
  {:else if consoleState.view === "automations"}
    <div class="inapp"><AutomationsPage /></div>
  {:else if consoleState.view === "notebook"}
    <div class="inapp"><NotebookPage /></div>
  {:else if consoleState.view === "subagents"}
    <div class="inapp"><SubagentsPage /></div>
  {:else if split}
    <Panes />
  {:else}
    <Workspace bind:modelSearchInput />
  {/if}
  <HarnessPanel />
</main>

<SettingsDialog />
<Preview />
<ContextMenu />
<Welcome />
<Splash />
<Dashboard />
<PermissionCard />
<ToolsPanel reserveWindowEdges={resizeEnabled} />
