<script lang="ts">
  import CubeAnim from "./CubeAnim.svelte";
  import Greeting from "./Greeting.svelte";
  import { tick } from "svelte";
  import {
    DISCIPLINE_ORDER,
    EFFORTS,
    effortLabel,
    type ProfileItem,
  } from "../lib/catalog";
  import {
    activeEffort,
    activeProfile,
    activeProject,
    activeThread,
    consoleState,
    estimateCostUsd,
    formatUsd,
    hasPricing,
    pricingState,
    selectProfile,
    setEffort,
    applyTeamSelection,
    submitMessage,
    teamSelectionState,
    teamState,
    type AttachmentEntry,
    type TeamStep,
  } from "../lib/store.svelte";
  import {
    PICKER_ROWS,
    chipSummary,
    cycleRowEffort,
    cycleRowValue,
    effortFromApi,
    resetTeam,
    rowEnabled,
    rowText,
    type TeamSelection,
  } from "../lib/team-select";

  interface Props {
    modelSearchInput?: HTMLInputElement | null;
  }

  let { modelSearchInput = $bindable(null) }: Props = $props();
  let logEl: HTMLDivElement | null = $state(null);

  const profile = $derived(activeProfile());
  const effort = $derived(activeEffort());
  const thread = $derived(activeThread());
  const messages = $derived(thread.messages);

  // --- Usage metrics (estimates; tokens are approximate) ---
  const nf = new Intl.NumberFormat("en-US");
  const fmtTok = (n: number) => nf.format(n);
  const fmtSecs = (ms: number) => `${(ms / 1000).toFixed(2)} s`;
  const msgCost = (m: (typeof messages)[number]) =>
    estimateCostUsd(m.tokIn ?? 0, m.tokCacheRead ?? 0, m.tokOut ?? 0, m.tokReason ?? 0);
  const session = $derived.by(() => {
    const replies = messages.filter((m) => m.sender !== "user");
    const sum = (k: "tokIn" | "tokOut" | "tokReason" | "tokCacheRead" | "ms") =>
      replies.reduce((n, m) => n + (m[k] ?? 0), 0);
    const tok = sum("tokIn") + sum("tokOut") + sum("tokReason");
    return {
      tok,
      ms: sum("ms"),
      cost: estimateCostUsd(sum("tokIn"), sum("tokCacheRead"), sum("tokOut"), sum("tokReason")),
    };
  });
  const priced = $derived(hasPricing(pricingState));

  const stepTokens = (s: TeamStep) => s.tokIn + s.tokOut + s.tokReason;
  const teamTotals = (steps: TeamStep[]) => ({
    failed: steps.filter((s) => s.status === "failed").length,
    tok: steps.reduce((n, s) => n + stepTokens(s), 0),
    ms: steps.reduce((n, s) => n + s.ms, 0),
    cost: estimateCostUsd(
      steps.reduce((n, s) => n + s.tokIn, 0),
      steps.reduce((n, s) => n + s.tokCache, 0),
      steps.reduce((n, s) => n + s.tokOut, 0),
      steps.reduce((n, s) => n + s.tokReason, 0),
    ),
  });
  const isWork = $derived(consoleState.area === "work");

  // --- Work team picker (Orchestrator + 3 sub-agents; Chat keeps single model) ---
  const workIds = $derived(consoleState.profiles.work.map((p) => p.id));
  let pickerRow = $state(0);
  let teamDraft: TeamSelection | null = $state(null);

  $effect(() => {
    if (consoleState.modelMenuOpen && isWork) {
      teamDraft = JSON.parse(JSON.stringify(teamSelectionState.work)) as TeamSelection;
      pickerRow = teamSelectionState.work.orchestrator ? 0 : 4;
    }
  });

  function commitTeam(next: TeamSelection): void {
    teamDraft = next;
    applyTeamSelection(next);
  }

  function movePickerRow(dir: 1 | -1): void {
    if (!teamDraft) return;
    let row = pickerRow;
    for (let n = 0; n < PICKER_ROWS.length; n++) {
      row = (row + dir + PICKER_ROWS.length) % PICKER_ROWS.length;
      if (rowEnabled(teamDraft, row)) break;
    }
    pickerRow = row;
  }

  function activatePickerRow(row: number): void {
    if (!teamDraft || !rowEnabled(teamDraft, row)) return;
    pickerRow = row;
    if (row === 5) {
      commitTeam({ ...teamDraft, team: resetTeam(teamDraft.team) });
    } else {
      commitTeam(cycleRowValue(teamDraft, row, workIds, true));
    }
  }

  function onTeamPickerKeydown(event: KeyboardEvent): void {
    if (!teamDraft) return;
    if (event.key === "ArrowDown") { event.preventDefault(); movePickerRow(1); }
    else if (event.key === "ArrowUp") { event.preventDefault(); movePickerRow(-1); }
    else if (event.key === "Tab") { event.preventDefault(); movePickerRow(event.shiftKey ? -1 : 1); }
    else if (event.key === "ArrowRight") { event.preventDefault(); commitTeam(cycleRowEffort(teamDraft, pickerRow, true)); }
    else if (event.key === "ArrowLeft") { event.preventDefault(); commitTeam(cycleRowEffort(teamDraft, pickerRow, false)); }
    else if (event.key === "Enter") { event.preventDefault(); activatePickerRow(pickerRow); }
    else if (event.key === "Escape") { event.preventDefault(); consoleState.modelMenuOpen = false; }
  }

  const teamChip = $derived(
    chipSummary(
      teamSelectionState.work.orchestrator,
      effortFromApi(teamSelectionState.work.orchEffortApi).label,
      teamSelectionState.work.team,
      teamSelectionState.work.singleModel,
      effortFromApi(teamSelectionState.work.singleEffortApi).label,
    ),
  );
  const wallIndex = 1 + Math.floor(Math.random() * 3);

  const groupedProfiles = $derived.by(() => {
    const list = consoleState.profiles[consoleState.area];
    const query = consoleState.modelSearchQuery.trim().toLowerCase();
    const groups: { version: string; items: ProfileItem[] }[] = [];

    for (const version of DISCIPLINE_ORDER) {
      const items = list.filter((item) => {
        if (item.discipline !== version) return false;
        if (!query) return true;
        return item.id.toLowerCase().includes(query);
      });
      if (items.length > 0) {
        groups.push({ version, items });
      }
    }
    return groups;
  });

  // Select a model, then commit the model and effort together.
  let pendingModel: string | null = $state(null);
  let activeGroupVersion: string | null = $state(null);
  let effortOnly = $state(false);
  let messageInput: HTMLTextAreaElement | null = $state(null);
  let modelPicker: HTMLDivElement | null = $state(null);
  const defaultProfile = $derived(consoleState.profiles[consoleState.area][0] ?? null);
  const activeGroup = $derived(
    groupedProfiles.find((group) => group.version === activeGroupVersion) ??
    groupedProfiles.find((group) => group.version === profile?.discipline) ??
    groupedProfiles[0]
  );

  $effect(() => {
    if (!consoleState.modelMenuOpen) {
      pendingModel = null;
      activeGroupVersion = null;
      effortOnly = false;
    }
  });

  $effect(() => {
    // Keep the initial composer compact, while showing Shift+Enter lines.
    const draft = consoleState.drafts[consoleState.area];
    if (messageInput) {
      messageInput.style.height = "auto";
      if (draft) messageInput.style.height = `${Math.min(132, messageInput.scrollHeight)}px`;
    }
  });

  async function pickEffort(level: (typeof EFFORTS)[number]): Promise<void> {
    if (pendingModel) selectProfile(pendingModel);
    setEffort(level);
    pendingModel = null;
    consoleState.modelMenuOpen = false;
    await tick();
    messageInput?.focus();
  }

  async function stageModel(modelId: string): Promise<void> {
    pendingModel = modelId;
    effortOnly = false;
    await tick();
    modelPicker?.querySelector<HTMLButtonElement>(".composer-effort-option[aria-selected='true']")?.focus();
  }

  async function toggleModelMenu(): Promise<void> {
    const wasEffortOnly = effortOnly;
    pendingModel = null;
    effortOnly = false;
    consoleState.modelMenuOpen = wasEffortOnly || !consoleState.modelMenuOpen;
    if (consoleState.modelMenuOpen) {
      await tick();
      modelSearchInput?.focus();
    }
  }

  async function toggleEffortMenu(event: MouseEvent): Promise<void> {
    const trigger = event.currentTarget as HTMLElement;
    const wasOpen = consoleState.modelMenuOpen && effortOnly;
    pendingModel = null;
    effortOnly = !wasOpen;
    consoleState.modelMenuOpen = !wasOpen;
    if (!wasOpen) {
      await tick();
      trigger.closest(".composer-inner")?.querySelector<HTMLButtonElement>(".composer-effort-option[aria-selected='true']")?.focus();
    }
  }

  // --- Attachments (local only: nothing is uploaded, copied, or persisted) ---
  const MAX_ATTACHMENTS = 10;
  const MAX_FILE_BYTES = 20 * 1024 * 1024;

  interface PendingAttachment {
    id: string;
    file: File;
    url?: string;
  }

  let pending = $state<PendingAttachment[]>([]);
  let attachError = $state("");
  let plusMenuOpen = $state(false);
  let dragOver = $state(false);
  let fileInput: HTMLInputElement | null = $state(null);
  let attachSeq = 0;

  const project = $derived(activeProject());

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  function addFiles(files: FileList | File[]): void {
    attachError = "";
    for (const file of Array.from(files)) {
      if (pending.length >= MAX_ATTACHMENTS) {
        attachError = `Too many files (max ${MAX_ATTACHMENTS}).`;
        break;
      }
      if (file.size > MAX_FILE_BYTES) {
        attachError = `"${file.name}" is too large (max 20 MB).`;
        continue;
      }
      pending = [
        ...pending,
        {
          id: `att-${++attachSeq}`,
          file,
          url: file.type.startsWith("image/") ? URL.createObjectURL(file) : undefined,
        },
      ];
    }
  }

  function removePending(id: string): void {
    const item = pending.find((p) => p.id === id);
    if (item?.url) URL.revokeObjectURL(item.url);
    pending = pending.filter((p) => p.id !== id);
  }

  function clearPending(): void {
    for (const item of pending) {
      if (item.url) URL.revokeObjectURL(item.url);
    }
    pending = [];
  }

  function openFilePicker(): void {
    plusMenuOpen = false;
    fileInput?.click();
  }

  async function pasteFromClipboard(): Promise<void> {
    plusMenuOpen = false;
    try {
      const items = await navigator.clipboard.read();
      const files: File[] = [];
      for (const item of items) {
        const imageType = item.types.find((t) => t.startsWith("image/"));
        if (imageType) {
          const blob = await item.getType(imageType);
          files.push(new File([blob], "pasted-image.png", { type: imageType }));
        }
      }
      if (files.length > 0) addFiles(files);
      else attachError = "No image on the clipboard. Press Ctrl+V to paste a screenshot.";
    } catch {
      attachError = "Clipboard unavailable here. Press Ctrl+V to paste a screenshot.";
    }
  }

  function onPaste(event: ClipboardEvent): void {
    const files = Array.from(event.clipboardData?.files ?? []);
    if (files.length > 0) {
      event.preventDefault();
      addFiles(files);
    }
  }

  function onDrop(event: DragEvent): void {
    event.preventDefault();
    dragOver = false;
    if (event.dataTransfer?.files) addFiles(event.dataTransfer.files);
  }

  function onWindowClick(event: MouseEvent): void {
    if (!plusMenuOpen) return;
    if (!(event.target as HTMLElement | null)?.closest(".attach-wrap")) {
      plusMenuOpen = false;
    }
  }

  function onWindowKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") plusMenuOpen = false;
  }

  async function onSubmit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    // Transfer previews to the message (fresh object URLs), then revoke the
    // composer preview URLs as the attachments leave the composer.
    const sent: AttachmentEntry[] = pending.map((item) => ({
      id: item.id,
      name: item.file.name,
      size: item.file.size,
      kind: item.file.type.startsWith("image/") ? "image" : "file",
      url: item.file.type.startsWith("image/") ? URL.createObjectURL(item.file) : undefined,
    }));
    clearPending();
    attachError = "";
    await submitMessage(sent.length > 0 ? sent : undefined);
    await tick();
    if (logEl) logEl.scrollTop = logEl.scrollHeight;
  }

  function onTextareaKeydown(event: KeyboardEvent): void {
    if (event.key === "Enter" && !event.shiftKey && !event.isComposing) {
      event.preventDefault();
      const form = (event.currentTarget as HTMLTextAreaElement).form;
      form?.requestSubmit();
    }
  }

  function onListKeydown(event: KeyboardEvent): void {
    const target = event.currentTarget as HTMLElement;
    const options = Array.from(target.querySelectorAll<HTMLButtonElement>(".model-option"));
    const idx = options.indexOf(document.activeElement as HTMLButtonElement);
    if (options.length === 0) return;

    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const next =
        idx === -1 ? (event.key === "ArrowDown" ? options[0] : options[options.length - 1]) : event.key === "ArrowDown"
          ? options[(idx + 1) % options.length]
          : options[(idx - 1 + options.length) % options.length];
      next.focus();
    } else if (event.key === "ArrowRight" && target.classList.contains("composer-group-list")) {
      event.preventDefault();
      target.parentElement?.querySelector<HTMLButtonElement>(".composer-picker-detail .model-option")?.focus();
    } else if (event.key === "ArrowLeft" && target.classList.contains("composer-picker-detail")) {
      event.preventDefault();
      target.parentElement?.querySelector<HTMLButtonElement>(".composer-group-list [aria-selected='true']")?.focus();
    }
  }
</script>

<svelte:window onclick={onWindowClick} onkeydown={onWindowKeydown} />

<section class="workspace" class:has-messages={messages.length > 0} style={messages.length === 0 ? `--wall:url(/bg/nebula-${consoleState.theme === "light" ? "light" : "night"}-${wallIndex}.jpg)` : "--wall:none"} aria-label={isWork ? "Work area" : "Chat area"}>
  <div class="workspace-top">
    <span class="session-chip" title="Session totals (estimated)">
      {#if !consoleState.engineConnected}≈ {/if}{fmtTok(session.tok)} tok · {fmtSecs(session.ms)} · {formatUsd(session.cost)}{#if !priced} · price not set{/if}
    </span>
    <button type="button" class="ctx-toggle" class:on={consoleState.traceOpen} aria-pressed={consoleState.traceOpen} title="Context panel" onclick={() => (consoleState.traceOpen = !consoleState.traceOpen)}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><rect x="1.5" y="2.5" width="13" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M10 2.5v11" stroke="currentColor" stroke-width="1.3"/></svg>
      {#if !consoleState.traceOpen}<span>Context</span>{/if}
    </button>
  </div>
  <div bind:this={logEl} class="conversation" role="log" aria-label="Messages" aria-live="polite">
    {#if messages.length === 0}
      <div class="empty-state">
        <CubeAnim mode="idle" size={150} />
        <Greeting />
      </div>
    {:else}
      <div class="conversation-inner">
        {#snippet teamCard(steps: TeamStep[], live: boolean)}
          {@const totals = teamTotals(steps)}
          <div class="team-card" aria-label="Team run">
            <div class="team-card-head">
              <strong>Team run</strong>
              <span>{steps.length} step{steps.length === 1 ? "" : "s"}{totals.failed ? ` · ${totals.failed} failed` : ""} · {fmtTok(totals.tok)} tok · {fmtSecs(totals.ms)} · {formatUsd(totals.cost)}</span>
            </div>
            {#each steps as step, i (i)}
              <div class="team-step" class:failed={step.status === "failed"}>
                <span class="team-agent">{step.agent}</span>
                <span class="team-phase">{step.phase}</span>
                <span class="team-status">{step.status === "working" && live ? "working…" : step.status}</span>
                <span class="team-nums">{step.effort} · {fmtSecs(step.ms)} · {fmtTok(stepTokens(step))} tok · {formatUsd(estimateCostUsd(step.tokIn, step.tokCache, step.tokOut, step.tokReason))}</span>
              </div>
              {#if step.note}
                <details class="team-note">
                  <summary>Handoff note — {step.agent}</summary>
                  <p>{step.note}</p>
                </details>
              {/if}
            {/each}
          </div>
        {/snippet}
        {#each messages as msg (msg.id)}
          <article class="message" class:user={msg.sender === "user"} class:error-card={msg.error}>
            <div class="message-head">
              <strong>{msg.sender === "user" ? "You" : msg.model}</strong>
              <span class="mono">{effortLabel(msg.effort)}</span>
            </div>
            {#if msg.teamRun}
              {@render teamCard(msg.teamRun.steps, false)}
            {/if}
            <p>{msg.text}</p>
            {#if msg.sender !== "user" && !msg.error}
              <div class="message-metrics">
                {#if !consoleState.engineConnected}≈ {/if}in {fmtTok(msg.tokIn ?? 0)} · cache {fmtTok(msg.tokCacheRead ?? 0)} · out {fmtTok(msg.tokOut ?? 0)} · reasoning {fmtTok(msg.tokReason ?? 0)} · total {fmtTok((msg.tokIn ?? 0) + (msg.tokOut ?? 0) + (msg.tokReason ?? 0))} tok · {fmtSecs(msg.ms ?? 0)} · {formatUsd(msgCost(msg))}
              </div>
            {/if}
            {#if msg.attachments && msg.attachments.length > 0}
              <div class="message-attachments">
                {#each msg.attachments as att (att.id)}
                  {#if att.kind === "image" && att.url}
                    <figure class="message-attachment image">
                      <img src={att.url} alt={att.name} />
                      <figcaption>{att.name} · {formatBytes(att.size)}</figcaption>
                    </figure>
                  {:else}
                    <span class="message-attachment file">{att.name} · {formatBytes(att.size)}</span>
                  {/if}
                {/each}
              </div>
            {/if}
          </article>
        {/each}
        {#if teamState.running && teamState.steps.length > 0}
          {@render teamCard(teamState.steps, true)}
        {/if}
        {#if consoleState.sending}
          <p class="thinking-row" role="status">Thinking…</p>
        {/if}
      </div>
    {/if}
  </div>

  <div class="composer-area">
    <div class="composer-inner">
      {#if consoleState.modelMenuOpen}
        <div bind:this={modelPicker} class="model-popover composer-picker" role="dialog" aria-label="Model and effort selector">
          <div class="model-popover-head">
            <svg viewBox="0 0 16 16" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true">
              <circle cx="6.8" cy="6.8" r="4.4"/><path d="m10.1 10.1 3.4 3.4" stroke-linecap="round"/>
            </svg>
            <label class="visually-hidden" for="composer-model-search">Search models</label>
            <input
              bind:this={modelSearchInput}
              id="composer-model-search"
              class="model-search"
              type="search"
              placeholder="Search models…"
              autocomplete="off"
              bind:value={consoleState.modelSearchQuery}
              onfocus={() => {
                pendingModel = null;
                effortOnly = false;
              }}
              oninput={() => {
                pendingModel = null;
                effortOnly = false;
                activeGroupVersion = null;
              }}
              onkeydown={(event) => {
                if (event.key === "ArrowDown") {
                  event.preventDefault();
                  modelPicker?.querySelector<HTMLButtonElement>(".composer-group-option[aria-selected='true']")?.focus();
                }
              }}
            />
            <button
              type="button"
              class="composer-picker-close"
              aria-label="Close model list"
              onclick={() => (consoleState.modelMenuOpen = false)}
            >✕</button>
          </div>

          {#if isWork && teamDraft}
            <div
              class="team-picker"
              role="listbox"
              aria-label="Orchestrator and sub-agent selector"
              tabindex="0"
              onkeydown={onTeamPickerKeydown}
            >
              {#each PICKER_ROWS as label, row (label)}
                {@const text = rowText(teamDraft, row)}
                {@const enabled = rowEnabled(teamDraft, row)}
                <button
                  type="button"
                  class="team-row"
                  class:selected={pickerRow === row}
                  role="option"
                  aria-selected={pickerRow === row}
                  disabled={!enabled}
                  onclick={() => activatePickerRow(row)}
                  onmouseenter={() => { if (enabled) pickerRow = row; }}
                >
                  <span class="team-row-label">{label}</span>
                  <span class="team-row-value">{text.value}</span>
                  {#if text.effort}<span class="team-row-effort">{text.effort}</span>{/if}
                </button>
              {/each}
              <p class="team-picker-note">Only 6.4 models can orchestrate</p>
              <p class="team-picker-hint">↑/↓ or Tab: row · ←/→: effort (Low / High / Max) · Enter: next model · Esc: close</p>
            </div>
          {:else if !effortOnly && !consoleState.profilesLoaded}
            <div class="empty-filter">Loading…</div>
          {:else if !effortOnly && consoleState.profilesError}
            <div class="empty-filter">{consoleState.profilesError}</div>
          {:else if groupedProfiles.length === 0 && !effortOnly}
            <div class="empty-filter">
              {consoleState.profiles[consoleState.area].length === 0
                ? "No models available."
                : "No matching models."}
            </div>
          {:else}
            {#if defaultProfile && !consoleState.modelSearchQuery.trim()}
              <button
                type="button"
                class="composer-default-option"
                title={defaultProfile.id}
                onclick={() => {
                  activeGroupVersion = defaultProfile.discipline;
                  void stageModel(defaultProfile.id);
                }}
              >
                <span>Default</span>
                <span class="default-model-name">{defaultProfile.id}</span>
                <span aria-hidden="true">›</span>
              </button>
            {/if}
            <div class="composer-picker-body">
              <div
                class="composer-group-list"
                role="listbox"
                aria-label="Model groups"
                tabindex="0"
                onkeydown={onListKeydown}
              >
                {#each groupedProfiles as group (group.version)}
                  <button
                    type="button"
                    class="model-option composer-group-option"
                    role="option"
                    aria-selected={activeGroup?.version === group.version}
                    onmouseenter={() => {
                      activeGroupVersion = group.version;
                      pendingModel = null;
                      effortOnly = false;
                    }}
                    onfocus={() => {
                      activeGroupVersion = group.version;
                      pendingModel = null;
                      effortOnly = false;
                    }}
                    onclick={() => {
                      activeGroupVersion = group.version;
                      pendingModel = null;
                      effortOnly = false;
                    }}
                  >
                    <span>{group.version}</span>
                    <span aria-hidden="true">›</span>
                  </button>
                {/each}
              </div>
              {#if pendingModel || effortOnly}
                <div class="composer-picker-detail" role="listbox" tabindex="0" aria-label="Effort selector" onkeydown={onListKeydown}>
                  <div class="composer-detail-heading">
                    <button
                      type="button"
                      class="composer-back"
                      aria-label="Back to models"
                      onclick={() => {
                        pendingModel = null;
                        effortOnly = false;
                      }}
                    >‹</button>
                    <span>{pendingModel ?? profile?.id ?? "Effort"}</span>
                  </div>
                  {#each EFFORTS as level (level)}
                    <button
                      type="button"
                      class="model-option composer-effort-option"
                      role="option"
                      aria-selected={effort === level}
                      onclick={() => pickEffort(level)}
                    >
                      <span>{effortLabel(level)}</span>
                      {#if effort === level}<span class="composer-selected-mark" aria-hidden="true">✓</span>{/if}
                    </button>
                  {/each}
                </div>
              {:else if activeGroup}
                <div class="composer-picker-detail" role="listbox" tabindex="0" aria-label="Models" onkeydown={onListKeydown}>
                  {#each activeGroup.items as item (item.id)}
                    {@const selected = profile?.id === item.id}
                    <button
                      type="button"
                      class="model-option composer-model-option"
                      role="option"
                      aria-selected={selected}
                      title={item.id}
                      onclick={() => stageModel(item.id)}
                    >
                      <span class="model-name">{item.id}</span>
                      <span class="composer-selected-mark" aria-hidden="true">{selected ? "✓" : "›"}</span>
                    </button>
                  {/each}
                </div>
              {/if}
            </div>
          {/if}
        </div>
      {/if}

      {#if isWork}
        <div class="composer-context">
          <span class="composer-context-chip">No project</span>
        </div>
      {/if}

      <form
        class="composer composer-redesign"
        class:drag-over={dragOver}
        onsubmit={onSubmit}
        ondragover={(event) => {
          event.preventDefault();
          dragOver = true;
        }}
        ondragleave={() => (dragOver = false)}
        ondrop={onDrop}
      >
        <input
          bind:this={fileInput}
          class="visually-hidden"
          type="file"
          multiple
          accept="image/*,.pdf,.txt,.md,.json,.csv,.ts,.js,.svelte,.rs,.py,.css,.html"
          onchange={() => {
            if (fileInput?.files) addFiles(fileInput.files);
            if (fileInput) fileInput.value = "";
          }}
        />
        {#if pending.length > 0}
          <div class="attach-chips" aria-label="Pending attachments">
            {#each pending as item (item.id)}
              <span class="attach-chip">
                {#if item.url}<img class="attach-thumb" src={item.url} alt="" />{/if}
                <span class="attach-name">{item.file.name}</span>
                <span class="attach-size">{formatBytes(item.file.size)}</span>
                <button type="button" class="attach-remove" aria-label={`Remove ${item.file.name}`} onclick={() => removePending(item.id)}>×</button>
              </span>
            {/each}
          </div>
        {/if}
        {#if attachError}
          <p class="attach-error" role="alert">{attachError}</p>
        {/if}
        <label class="visually-hidden" for="message-input">Message</label>
        <textarea
          id="message-input"
          bind:this={messageInput}
          rows="1"
          required={pending.length === 0}
          placeholder={isWork ? "Describe your task…" : "Write a message…"}
          bind:value={consoleState.drafts[consoleState.area]}
          onkeydown={onTextareaKeydown}
          onpaste={onPaste}
        ></textarea>

        <div class="composer-actions">
          <div class="composer-controls">
            <button
              type="button"
              class="composer-chip model-trigger"
              aria-expanded={consoleState.modelMenuOpen && !effortOnly}
              aria-haspopup="dialog"
              title="Select model (Ctrl+K)"
              onclick={toggleModelMenu}
            >
              <span class="composer-chip-model">{isWork ? teamChip : (profile?.id ?? "Select model")}</span>
              <svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="m3 4.5 3 3 3-3" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
            {#if !isWork}
            <button
              type="button"
              class="composer-chip effort-trigger"
              aria-expanded={consoleState.modelMenuOpen && effortOnly}
              aria-haspopup="dialog"
              title="Select effort"
              onclick={toggleEffortMenu}
            >
              <span class="composer-effort-label">Effort</span>
              <span>{effortLabel(effort)}</span>
              <svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="m3 4.5 3 3 3-3" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
            {/if}
          </div>

          <div class="composer-buttons">
            <div class="attach-wrap">
              <button
                type="button"
                class="composer-tool"
                aria-label="Add attachments"
                title="Add attachments"
                aria-haspopup="menu"
                aria-expanded={plusMenuOpen}
                onclick={() => (plusMenuOpen = !plusMenuOpen)}
              >
                <svg viewBox="0 0 20 20" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><path d="M10 4v12M4 10h12"/></svg>
              </button>
              {#if plusMenuOpen}
                <div class="attach-menu" role="menu" aria-label="Attachment options">
                  <button type="button" role="menuitem" onclick={openFilePicker}>Add photos or files</button>
                  <button
                    type="button"
                    role="menuitem"
                    disabled={!project}
                    title={!project ? "Choose a project first" : "Add from project"}
                    onclick={openFilePicker}
                  >
                    Add from project
                    {#if !project}<span class="attach-menu-note">Choose a project first</span>{/if}
                  </button>
                  <button type="button" role="menuitem" onclick={pasteFromClipboard}>Paste screenshot</button>
                </div>
              {/if}
            </div>
            <button type="button" class="composer-tool" disabled aria-label="Voice input unavailable" title="Voice input unavailable">
              <svg viewBox="0 0 20 20" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><rect x="7" y="2.5" width="6" height="10" rx="3"/><path d="M4.5 10v.5a5.5 5.5 0 0 0 11 0V10M10 16v2M7 18h6"/></svg>
            </button>
            <button class="send-cube composer-send" type="submit" aria-label="Send" title="Send" disabled={consoleState.sending}>
              <img src={consoleState.theme === "light" ? "/logo/logo-night.png" : "/logo/logo-light.png"} alt="" />
            </button>
          </div>
        </div>
      </form>
    </div>
  </div>
</section>
