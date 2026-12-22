<script lang="ts">
  import FolderPicker from "./FolderPicker.svelte";
  import ContextPicker from "./ContextPicker.svelte";
  import CubeAnim from "./CubeAnim.svelte";
  import Greeting from "./Greeting.svelte";
  import InlineEditor from "./InlineEditor.svelte";
  import MessageBody from "./MessageBody.svelte";
  import MessageActions from "./MessageActions.svelte";
  import { tools } from "../lib/tools.svelte";
  import ModelMenu from "./ModelMenu.svelte";
  import { openContextMenu } from "../lib/context-menu.svelte";
  import { stripInline } from "../lib/inline";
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
    busyThreads,
    consoleState,
    editLastUser,
    estimateCostUsd,
    formatUsd,
    hasPricing,
    regenerateLast,
    pricingState,
    selectProfile,
    setEffort,
    submitMessage,
    type AttachmentEntry,
  } from "../lib/store.svelte";
  interface Props {
    modelSearchInput?: HTMLInputElement | null;
  }

  let { modelSearchInput = $bindable(null) }: Props = $props();
  let logEl: HTMLDivElement | null = $state(null);

  const profile = $derived(activeProfile());
  const effort = $derived(activeEffort());
  const thread = $derived(activeThread());
  const messages = $derived(thread.messages);
  const lastUserId = $derived([...messages].reverse().find((m) => m.sender === "user")?.id);
  const canResend = $derived(!thread.id.startsWith("old-") && !busyThreads[thread.id]);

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

  const isWork = $derived(consoleState.area === "work");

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
  let chatEditor: ReturnType<typeof InlineEditor> | null = $state(null);
  const chatOthers = $derived(consoleState.draftFiles[consoleState.area].filter((f) => f.kind !== "image"));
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

  async function pickEffort(level: (typeof EFFORTS)[number]): Promise<void> {
    if (pendingModel) selectProfile(pendingModel);
    setEffort(level);
    pendingModel = null;
    consoleState.modelMenuOpen = false;
    await tick();
    chatEditor?.focus();
  }

  async function stageModel(modelId: string): Promise<void> {
    pendingModel = modelId;
    effortOnly = false;
    await tick();
    modelPicker?.querySelector<HTMLButtonElement>(".composer-effort-option[aria-selected='true']")?.focus();
  }

  // One click picks the model; effort has its own button.
  async function pickChatModel(id: string): Promise<void> {
    selectProfile(id);
    consoleState.modelMenuOpen = false;
    await tick();
    chatEditor?.focus();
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
  let attachError = $state("");
  let plusMenuOpen = $state(false);
  let dragOver = $state(false);
  let fileInput: HTMLInputElement | null = $state(null);

  const project = $derived(activeProject());

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  function addFiles(files: FileList | File[]): void {
    attachError = "";
    chatEditor?.insertFiles(Array.from(files));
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

  function onDrop(event: DragEvent): void {
    dragOver = false;
    if (event.defaultPrevented) return;
    event.preventDefault();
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

  // Follow a reply while it is being written.
  $effect(() => {
    const last = messages.at(-1);
    if (!last?.streaming) return;
    void last.text;
    void tick().then(() => {
      if (logEl) logEl.scrollTop = logEl.scrollHeight;
    });
  });

  async function onSubmit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const area = consoleState.area;
    const sent = consoleState.draftFiles[area].map((f) => ({ ...f }));
    if (!stripInline(consoleState.drafts[area]).trim() && sent.length === 0) return;
    if (busyThreads[thread.id]) return;
    const asked = thread;
    consoleState.draftFiles[area] = [];
    attachError = "";
    await submitMessage(sent.length > 0 ? sent : undefined);
    // The store puts the text back after an error; put the files back with it.
    if (asked.messages.at(-1)?.error && consoleState.draftFiles[area].length === 0) consoleState.draftFiles[area] = sent;
    await tick();
    if (logEl) logEl.scrollTop = logEl.scrollHeight;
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

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section oncontextmenu={(event) => { if (!isWork) openContextMenu(event, 0); }} class="workspace" class:has-messages={messages.length > 0} style={messages.length === 0 ? `--wall:url(/bg/nebula-${consoleState.theme === "light" ? "light" : "night"}-${wallIndex}.jpg)` : "--wall:none"} aria-label={isWork ? "Work area" : "Chat area"}>
  <div class="workspace-top">
    <span class="session-chip" title="Session totals (estimated)">
      {#if !consoleState.engineConnected}≈ {/if}{fmtTok(session.tok)} tok · {fmtSecs(session.ms)} · {formatUsd(session.cost)}{#if !priced} · price not set{/if}
    </span>
    <button type="button" class="ctx-toggle" class:on={consoleState.traceOpen} aria-pressed={consoleState.traceOpen} aria-label="Context panel" title="Context panel" onclick={() => (consoleState.traceOpen = !consoleState.traceOpen)}>
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><rect x="1.5" y="2.5" width="13" height="11" rx="2" fill="none" stroke="currentColor" stroke-width="1.3"/><path d="M10 2.5v11" stroke="currentColor" stroke-width="1.3"/></svg>
    </button>
    <button type="button" class="ctx-toggle" class:on={tools.open} aria-pressed={tools.open} aria-label="Open file and browser panel" title="Open file and browser" onclick={() => (tools.open = !tools.open)}>+</button>
  </div>
  <div bind:this={logEl} class="conversation" role="log" aria-label="Messages" aria-live="polite">
    {#if messages.length === 0}
      <div class="empty-state">
        <CubeAnim mode="idle" size={150} />
        <Greeting />
      </div>
    {:else}
      <div class="conversation-inner">
        {#each messages as msg (msg.id)}
          <article class="message" class:user={msg.sender === "user"} class:error-card={msg.error}>
            <div class="message-head">
              <strong>{msg.sender === "user" ? "You" : msg.model}</strong>
              <span class="mono">{effortLabel(msg.effort)}</span>
            </div>
            <MessageBody text={msg.text} attachments={msg.attachments} />
            {#if msg.sender === "user"}
              <MessageActions role="user" text={msg.text} canEdit={canResend && msg.id === lastUserId} onedit={() => editLastUser(thread.id)} />
            {/if}
            {#if msg.sender !== "user" && !msg.error && !msg.streaming}
              {#if msg.files?.length}
                <div class="message-files">{msg.files.join(" · ")}</div>
              {/if}
              {#if msg.runs?.length}
                <details class="message-runs">
                  <summary>Python ran {msg.runs.length} time{msg.runs.length > 1 ? "s" : ""}</summary>
                  {#each msg.runs as run}<pre>{run}</pre>{/each}
                </details>
              {/if}
              <MessageActions role="assistant" text={msg.text} canRegenerate={canResend && msg.id === messages.at(-1)?.id} onregenerate={() => void regenerateLast(thread.id)} />
              <div class="message-metrics">
                {#if !consoleState.engineConnected}≈ {/if}in {fmtTok(msg.tokIn ?? 0)} · cache {fmtTok(msg.tokCacheRead ?? 0)} · out {fmtTok(msg.tokOut ?? 0)} · reasoning {fmtTok(msg.tokReason ?? 0)} · total {fmtTok((msg.tokIn ?? 0) + (msg.tokOut ?? 0) + (msg.tokReason ?? 0))} tok · {fmtSecs(msg.ms ?? 0)} · {formatUsd(msgCost(msg))}
              </div>
            {/if}
          </article>
        {/each}
        {#if (consoleState.sending || busyThreads[thread.id]) && !messages.at(-1)?.streaming}
          <p class="thinking-row" role="status">Thinking…</p>
        {/if}
      </div>
    {/if}
  </div>

  <div class="composer-area">
    <div class="composer-inner">
      {#if consoleState.modelMenuOpen}
        <div bind:this={modelPicker} class:chat-models={!effortOnly} class:work-models={isWork && !effortOnly} class="model-popover composer-picker" role="dialog" aria-label="Model and effort selector">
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
                  modelPicker?.querySelector<HTMLButtonElement>(".mm-item[aria-selected='true'], .composer-group-option[aria-selected='true']")?.focus();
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

          {#if !effortOnly && !consoleState.profilesLoaded}
            <div class="empty-filter">Loading…</div>
          {:else if !effortOnly && consoleState.profilesError}
            <div class="empty-filter">{consoleState.profilesError}</div>
          {:else if groupedProfiles.length === 0 && !effortOnly}
            <div class="empty-filter">
              {consoleState.profiles[consoleState.area].length === 0
                ? "No models available."
                : "No matching models."}
            </div>
          {:else if !effortOnly}
            <ModelMenu area={consoleState.area} selected={profile?.id ?? ""} query={consoleState.modelSearchQuery} onpick={pickChatModel} />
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
        {#if attachError}
          <p class="attach-error" role="alert">{attachError}</p>
        {/if}
        <label class="visually-hidden" for="message-input">Message</label>
        {#if chatOthers.length > 0}
          <div class="attach-chips" aria-label="Pending attachments">
            {#each chatOthers as item (item.id)}
              <span class="attach-chip">
                <span class="attach-name">{item.name}</span>
                <span class="attach-size">{formatBytes(item.size)}</span>
                <button type="button" class="attach-remove" aria-label={`Remove ${item.name}`} onclick={() => (consoleState.draftFiles[consoleState.area] = consoleState.draftFiles[consoleState.area].filter((f) => f.id !== item.id))}>×</button>
              </span>
            {/each}
          </div>
        {/if}
        {#key consoleState.area}
          <InlineEditor
          bind:this={chatEditor}
          bind:value={consoleState.drafts[consoleState.area]}
          bind:files={consoleState.draftFiles[consoleState.area]}
          id="message-input"
          label="Message"
          placeholder={isWork ? "Describe your task…" : "Write a message…"}
          onerror={(message) => (attachError = message)}
        />
          {/key}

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
              <span class="composer-chip-model">{profile?.id ?? "Select model"}</span>
              <svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="m3 4.5 3 3 3-3" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
            <button
              type="button"
              class="composer-chip effort-trigger"
              aria-expanded={consoleState.modelMenuOpen && effortOnly}
              aria-haspopup="dialog"
              title={isWork ? "Select effort" : "This router has a fixed effort"}
              disabled={!isWork}
              onclick={toggleEffortMenu}
            >
              <span class="composer-effort-label">Effort</span>
              <span>{effortLabel(effort)}</span>
              <svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="m3 4.5 3 3 3-3" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </button>
            <FolderPicker />
            <ContextPicker />
            {#if isWork}
              {#if consoleState.pythonAvailable}
                <button type="button" class="composer-chip python-trigger" class:on={consoleState.workPython} aria-pressed={consoleState.workPython} title="Let the agent run Python in a sandbox (no network, no files) while it answers" onclick={() => (consoleState.workPython = !consoleState.workPython)}>Python</button>
                <button type="button" class="composer-chip check-trigger" class:on={consoleState.workCheck} aria-pressed={consoleState.workCheck} title="Run the code in a sandbox and fix it until the checks pass (Python)" onclick={() => (consoleState.workCheck = !consoleState.workCheck)}>Check</button>
              {:else}
                <button type="button" class="composer-chip python-trigger" disabled title="Python sandbox is Linux only">Python · Linux only</button>
                <button type="button" class="composer-chip check-trigger" disabled title="Python sandbox is Linux only">Check · Linux only</button>
              {/if}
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
            <button class="send-cube composer-send" type="submit" aria-label="Send" title="Send" disabled={consoleState.sending || busyThreads[thread.id]}>
              <img src={consoleState.theme === "light" ? "/logo/logo-night.png" : "/logo/logo-light.png"} alt="" />
            </button>
          </div>
        </div>
      </form>
    </div>
  </div>
</section>
