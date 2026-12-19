<script lang="ts">
  import {
    ORCHESTRATOR_LOCK_MESSAGE,
    assertCanOrchestrate,
    compileAgentSystemPrompt,
    generateAgentMockReply,
    loadAgentCatalog,
    loadSelectedOrchestratorId,
    resetAgentRecord,
    saveAgentCatalog,
    saveSelectedOrchestratorId,
    type AgentLessonStatus,
    type AgentMemoryScope,
    type AgentRecord,
    type AgentTrainingStatus,
  } from "../lib/agents-data";
  import { DISCIPLINE_ORDER, EFFORTS, effortLabel, type DisciplineVersion, type Effort } from "../lib/catalog";
  import { consoleState, estimateTokens } from "../lib/store.svelte";
  import { AGENT_HOW_IT_WORKS } from "../lib/agent-howto";

  type TopTab = "orchestrator" | "subagents" | "bots" | "all";
  type DetailTab =
    | "how" | "character"
    | "rules"
    | "skills"
    | "memory"
    | "lessons"
    | "training"
    | "prompt";

  const initialCatalog = loadAgentCatalog();
  let catalog: AgentRecord[] = $state(initialCatalog);
  let activeTopTab: TopTab = $state("orchestrator");
  let activeOrchestratorId: string = $state(loadSelectedOrchestratorId(initialCatalog));
  let selectedAgentId: string | null = $state(null);
  let activeDetailTab: DetailTab = $state("character");
  let lockNotice = $state("");

  // All models table state
  type SortKey = "displayName" | "tier" | "area" | "contextBudget" | "canOrchestrate" | "effortDefault";
  let tableSearch = $state("");
  let sortKey: SortKey = $state("tier");
  let sortDir: 1 | -1 = $state(-1);

  // Detail add forms
  let newDoRule = $state("");
  let newDontRule = $state("");
  let newSkillName = $state("");
  let newSkillDesc = $state("");
  let newMemScope: AgentMemoryScope = $state("domain");
  let newMemText = $state("");
  let newMemSource = $state("manual");
  let newLessonTitle = $state("");
  let newLessonGate = $state("Format Gate");
  let newLessonRule = $state("");

  // Session-only mock chat inside detail prompt preview
  interface MockMsg {
    id: number;
    sender: "user" | "agent";
    text: string;
  }
  let mockSeq = 1;
  let mockLogs: Record<string, MockMsg[]> = $state({});
  let mockDraft = $state("");

  const nf = new Intl.NumberFormat("en-US");
  const fmt = (n: number) => nf.format(n);

  const allProfiles = $derived(catalog.filter((a) => a.kind === "profile"));
  const eligibleOrchestrators = $derived(allProfiles.filter((a) => a.canOrchestrate));
  const lockedProfiles = $derived(allProfiles.filter((a) => !a.canOrchestrate));
  const coreBots = $derived(catalog.filter((a) => a.kind === "bot"));
  const orchestratorController = $derived(catalog.find((a) => a.kind === "orchestrator") ?? null);

  const activeOrchestrator = $derived(
    eligibleOrchestrators.find((a) => a.id === activeOrchestratorId) ??
      eligibleOrchestrators[0] ??
      null,
  );

  const delegatedSubagents = $derived.by(() => {
    if (!activeOrchestrator) return [] as AgentRecord[];
    return activeOrchestrator.delegatesTo
      .map((id) => catalog.find((a) => a.id === id))
      .filter((a): a is AgentRecord => Boolean(a));
  });

  const subagentsByTier = $derived.by(() =>
    DISCIPLINE_ORDER.map((tier: DisciplineVersion) => ({
      tier,
      items: allProfiles.filter((a) => a.tier === tier),
    })),
  );

  const sortedProfiles = $derived.by(() => {
    const q = tableSearch.trim().toLowerCase();
    const list = allProfiles.filter((a) => {
      if (!q) return true;
      return (
        a.displayName.toLowerCase().includes(q) ||
        a.tier.includes(q) ||
        a.area.includes(q) ||
        a.effortDefault.toLowerCase().includes(q)
      );
    });
    return [...list].sort((a, b) => {
      const av = a[sortKey];
      const bv = b[sortKey];
      const cmp =
        typeof av === "number" && typeof bv === "number"
          ? av - bv
          : typeof av === "boolean" && typeof bv === "boolean"
            ? Number(av) - Number(bv)
            : String(av).localeCompare(String(bv));
      return cmp * sortDir;
    });
  });

  const selectedAgent = $derived(
    selectedAgentId ? catalog.find((a) => a.id === selectedAgentId) ?? null : null,
  );

  const livePrompt = $derived(selectedAgent ? compileAgentSystemPrompt(selectedAgent) : "");
  const livePromptTokens = $derived(estimateTokens(livePrompt));

  function persistCatalog(): void {
    if (selectedAgent) {
      selectedAgent.systemPromptPreview = compileAgentSystemPrompt(selectedAgent);
    }
    saveAgentCatalog(catalog);
  }

  function pickOrchestrator(agent: AgentRecord): void {
    const check = assertCanOrchestrate(agent);
    if (!check.ok) {
      lockNotice = check.reason;
      return;
    }
    lockNotice = "";
    activeOrchestratorId = agent.id;
    saveSelectedOrchestratorId(agent);
  }

  function openDetail(id: string, tab: DetailTab = "character"): void {
    selectedAgentId = id;
    activeDetailTab = tab;
  }

  function sortTableBy(key: SortKey): void {
    if (sortKey === key) {
      sortDir = sortDir === 1 ? -1 : 1;
    } else {
      sortKey = key;
      sortDir = key === "tier" || key === "contextBudget" ? -1 : 1;
    }
  }

  function resetCurrentAgent(): void {
    if (!selectedAgentId) return;
    const fresh = resetAgentRecord(selectedAgentId);
    if (!fresh) return;
    catalog = catalog.map((a) => (a.id === selectedAgentId ? fresh : a));
    saveAgentCatalog(catalog);
  }

  function setAgentEffort(level: Effort): void {
    if (!selectedAgent) return;
    selectedAgent.effortDefault = level;
    persistCatalog();
  }

  function addRule(kind: "do" | "dont", e: SubmitEvent): void {
    e.preventDefault();
    if (!selectedAgent) return;
    const val = (kind === "do" ? newDoRule : newDontRule).trim();
    if (!val) return;
    if (kind === "do") {
      selectedAgent.rules.doRules = [...selectedAgent.rules.doRules, val];
      newDoRule = "";
    } else {
      selectedAgent.rules.dontRules = [...selectedAgent.rules.dontRules, val];
      newDontRule = "";
    }
    persistCatalog();
  }

  function removeRule(kind: "do" | "dont", idx: number): void {
    if (!selectedAgent) return;
    if (kind === "do") {
      selectedAgent.rules.doRules = selectedAgent.rules.doRules.filter((_, i) => i !== idx);
    } else {
      selectedAgent.rules.dontRules = selectedAgent.rules.dontRules.filter((_, i) => i !== idx);
    }
    persistCatalog();
  }

  function toggleSkill(skillId: string): void {
    if (!selectedAgent) return;
    const sk = selectedAgent.skills.find((s) => s.id === skillId);
    if (!sk) return;
    sk.enabled = !sk.enabled;
    persistCatalog();
  }

  function addSkill(e: SubmitEvent): void {
    e.preventDefault();
    if (!selectedAgent || !newSkillName.trim()) return;
    selectedAgent.skills = [
      ...selectedAgent.skills,
      {
        id: `sk-${Date.now()}`,
        name: newSkillName.trim(),
        description: newSkillDesc.trim() || "Custom capability.",
        enabled: true,
      },
    ];
    newSkillName = "";
    newSkillDesc = "";
    persistCatalog();
  }

  function removeSkill(skillId: string): void {
    if (!selectedAgent) return;
    selectedAgent.skills = selectedAgent.skills.filter((s) => s.id !== skillId);
    persistCatalog();
  }

  function addMemory(e: SubmitEvent): void {
    e.preventDefault();
    if (!selectedAgent || !newMemText.trim()) return;
    selectedAgent.memory = [
      {
        id: `mem-${Date.now()}`,
        scope: newMemScope,
        text: newMemText.trim().slice(0, 500),
        source: newMemSource.trim() || "manual",
        stale: false,
      },
      ...selectedAgent.memory,
    ];
    newMemText = "";
    persistCatalog();
  }

  function toggleMemoryStale(memId: string): void {
    if (!selectedAgent) return;
    const m = selectedAgent.memory.find((x) => x.id === memId);
    if (!m) return;
    m.stale = !m.stale;
    persistCatalog();
  }

  function removeMemory(memId: string): void {
    if (!selectedAgent) return;
    selectedAgent.memory = selectedAgent.memory.filter((x) => x.id !== memId);
    persistCatalog();
  }

  function addLesson(e: SubmitEvent): void {
    e.preventDefault();
    if (!selectedAgent || !newLessonTitle.trim() || !newLessonRule.trim()) return;
    selectedAgent.lessons = [
      {
        id: `les-${Date.now()}`,
        version: selectedAgent.lessons.length + 1,
        title: newLessonTitle.trim(),
        gate: newLessonGate,
        rule: newLessonRule.trim(),
        status: "candidate",
        createdAt: Date.now(),
      },
      ...selectedAgent.lessons,
    ];
    newLessonTitle = "";
    newLessonRule = "";
    persistCatalog();
  }

  function setLessonStatus(lessonId: string, next: AgentLessonStatus): void {
    if (!selectedAgent) return;
    const l = selectedAgent.lessons.find((x) => x.id === lessonId);
    if (!l) return;
    l.status = next;
    persistCatalog();
  }

  function setTrainingStatus(next: AgentTrainingStatus): void {
    if (!selectedAgent) return;
    selectedAgent.trainingStatus = next;
    persistCatalog();
  }

  function sendMockChat(e: SubmitEvent): void {
    e.preventDefault();
    if (!selectedAgent || !mockDraft.trim()) return;
    const text = mockDraft.trim();
    mockDraft = "";
    const cur = mockLogs[selectedAgent.id] ?? [];
    mockLogs = {
      ...mockLogs,
      [selectedAgent.id]: [
        ...cur,
        { id: mockSeq++, sender: "user", text },
        { id: mockSeq++, sender: "agent", text: generateAgentMockReply(selectedAgent, text) },
      ],
    };
  }

  const TOP_TABS: { id: TopTab; label: string }[] = [
    { id: "orchestrator", label: "Orchestrator" },
    { id: "subagents", label: "Subagents" },
    { id: "bots", label: "Bots" },
    { id: "all", label: "All models" },
  ];

  const DETAIL_TABS: { id: DetailTab; label: string }[] = [
    { id: "how", label: "How it works" },
    { id: "character", label: "Character" },
    { id: "rules", label: "Rules" },
    { id: "skills", label: "Skills" },
    { id: "memory", label: "Memory" },
    { id: "lessons", label: "Lessons" },
    { id: "training", label: "Training" },
    { id: "prompt", label: "System prompt preview" },
  ];
</script>

<div class="sp">
  {#if selectedAgent}
    {@const promotedCount = selectedAgent.lessons.filter((l) => l.status === "promoted").length}
    <div class="sp-wrap">
      <div class="detail-bar">
        <button type="button" class="btn-ghost" onclick={() => (selectedAgentId = null)}>
          ← Back to catalog
        </button>
        <div class="bar-right">
          <button type="button" class="btn-ghost" onclick={resetCurrentAgent}>Reset defaults</button>
        </div>
      </div>

      <section class="hero">
        <div class="avatar lg" aria-hidden="true">{selectedAgent.displayName[0]}</div>
        <div class="hero-info">
          <div class="hero-row">
            <h1>{selectedAgent.displayName}</h1>
            <span class="pill">{selectedAgent.tier} · {selectedAgent.discipline}</span>
            <span class="pill">{selectedAgent.systemLayer}</span>
            <span class="pill mono">{fmt(selectedAgent.contextBudget)}</span>
            {#if selectedAgent.canOrchestrate}
              <span class="pill ok">Can orchestrate (6.4)</span>
            {:else}
              <span class="pill">{ORCHESTRATOR_LOCK_MESSAGE}</span>
            {/if}
          </div>
          <p class="hero-sub">{selectedAgent.functionalResponsibility}</p>
          <p class="hero-meta">
            Area: <strong>{selectedAgent.area}</strong> ·
            Role: <strong>{selectedAgent.role}</strong> ·
            Persona: <strong>{selectedAgent.persona}</strong> ·
            Character: <strong>{selectedAgent.character}</strong> ·
            Training: <strong>{selectedAgent.trainingStatus}</strong> ·
            Score: <strong>{selectedAgent.scoreLabel}</strong> ·
            Lessons: <strong>{promotedCount}</strong> / {selectedAgent.lessons.length}
          </p>
        </div>
      </section>

      <div class="tabs" role="tablist" aria-label="Agent detail tabs">
        {#each DETAIL_TABS as t (t.id)}
          <button
            type="button"
            role="tab"
            class="tab"
            class:on={activeDetailTab === t.id}
            aria-selected={activeDetailTab === t.id}
            onclick={() => (activeDetailTab = t.id)}
          >
            {t.label}
          </button>
        {/each}
      </div>

      {#if activeDetailTab === "how"}
        {@const how = AGENT_HOW_IT_WORKS[selectedAgent.id.replace(/\*$/, "")] ?? AGENT_HOW_IT_WORKS[selectedAgent.displayName]}
        <section class="how">
          {#if how}
            <p class="how-en">{how.en}</p>
            <p class="how-tr" lang="tr">{how.tr}</p>
          {:else}
            <p>Working style for this profile is defined by its tier team; see the 12 core Work agents.</p>
          {/if}
        </section>
      {:else if activeDetailTab === "character"}
        <div class="panel-grid">
          <section class="card">
            <h2>Identity & Voice</h2>
            <div class="form-grid">
              <label class="field">
                <span>Voice & Tone</span>
                <textarea rows="3" bind:value={selectedAgent.voice} oninput={persistCatalog}></textarea>
              </label>
              <div class="field">
                <span>Default Effort</span>
                <div class="seg-row" role="radiogroup" aria-label="Default effort">
                  {#each EFFORTS as lvl (lvl)}
                    <button
                      type="button"
                      role="radio"
                      class:on={selectedAgent.effortDefault === lvl}
                      aria-checked={selectedAgent.effortDefault === lvl}
                      onclick={() => setAgentEffort(lvl)}
                    >
                      {effortLabel(lvl)}
                    </button>
                  {/each}
                </div>
              </div>
            </div>
          </section>

          <section class="card">
            <h2>Architecture & Delegation</h2>
            <dl class="kv-list">
              <div><dt>Thinking capability</dt><dd>{selectedAgent.thinkingCapability}</dd></div>
              <div><dt>Engine</dt><dd class="mono">subq-savant-1.4 (max output 128,000)</dd></div>
              <div><dt>Source citation</dt><dd class="mono">{selectedAgent.sourceRef}</dd></div>
              <div>
                <dt>Delegates to</dt>
                <dd>
                  {#if selectedAgent.delegatesTo.length === 0}
                    None (returns structured 7-field handoff)
                  {:else}
                    <div class="chip-row">
                      {#each selectedAgent.delegatesTo as targetId (targetId)}
                        <button type="button" class="pill-btn mono" onclick={() => openDetail(targetId)}>
                          {targetId}
                        </button>
                      {/each}
                    </div>
                  {/if}
                </dd>
              </div>
              <div><dt>Handoff evidence rule</dt><dd>{selectedAgent.handoffEvidence}</dd></div>
            </dl>
          </section>
        </div>
      {:else if activeDetailTab === "rules"}
        <div class="panel-grid">
          <section class="card">
            <h2>Authority Boundary</h2>
            <label class="field">
              <span>Boundary Rule</span>
              <textarea rows="3" bind:value={selectedAgent.rules.authorityBoundary} oninput={persistCatalog}></textarea>
            </label>
            <h3>Do Rules</h3>
            <ul class="item-list">
              {#each selectedAgent.rules.doRules as rule, i (i)}
                <li>
                  <span>{rule}</span>
                  <button type="button" class="x-btn" aria-label="Remove rule" onclick={() => removeRule("do", i)}>✕</button>
                </li>
              {/each}
            </ul>
            <form class="inline-add" onsubmit={(e) => addRule("do", e)}>
              <input type="text" placeholder="Add a required behavior…" bind:value={newDoRule} />
              <button type="submit" class="btn-ghost">Add</button>
            </form>
          </section>

          <section class="card">
            <h2>Prohibitions</h2>
            <ul class="item-list">
              {#each selectedAgent.rules.dontRules as rule, i (i)}
                <li>
                  <span>{rule}</span>
                  <button type="button" class="x-btn" aria-label="Remove rule" onclick={() => removeRule("dont", i)}>✕</button>
                </li>
              {/each}
            </ul>
            <form class="inline-add" onsubmit={(e) => addRule("dont", e)}>
              <input type="text" placeholder="Add a prohibition…" bind:value={newDontRule} />
              <button type="submit" class="btn-ghost">Add</button>
            </form>
            <h3>7-Field Handoff Contract</h3>
            <p class="mono muted-note">source · target · problem · evidence · alternatives · uncertainties · requested_action</p>
          </section>
        </div>
      {:else if activeDetailTab === "skills"}
        <section class="card">
          <h2>Skills</h2>
          <ul class="skill-list">
            {#each selectedAgent.skills as sk (sk.id)}
              <li class:off={!sk.enabled}>
                <label class="skill-check">
                  <input type="checkbox" checked={sk.enabled} onchange={() => toggleSkill(sk.id)} />
                  <div>
                    <strong>{sk.name}</strong>
                    <p>{sk.description}</p>
                  </div>
                </label>
                <button type="button" class="x-btn" aria-label="Remove skill" onclick={() => removeSkill(sk.id)}>✕</button>
              </li>
            {/each}
          </ul>
          <form class="add-box" onsubmit={addSkill}>
            <div class="inline-add">
              <input type="text" required placeholder="Skill name" bind:value={newSkillName} />
              <input type="text" placeholder="Description" bind:value={newSkillDesc} />
              <button type="submit" class="btn-ghost">Add skill</button>
            </div>
          </form>
        </section>
      {:else if activeDetailTab === "memory"}
        <section class="card">
          <h2>Memory</h2>
          <p class="muted-note">Atomic facts (&le;500 chars). Stale items are excluded from compiled prompts.</p>
          <form class="add-box" onsubmit={addMemory}>
            <div class="add-row">
              <select bind:value={newMemScope} aria-label="Memory scope">
                <option value="domain">domain</option>
                <option value="preference">preference</option>
                <option value="decision">decision</option>
                <option value="constraint">constraint</option>
              </select>
              <input type="text" placeholder="Source" bind:value={newMemSource} />
            </div>
            <div class="inline-add">
              <input type="text" maxlength="500" required placeholder="Add atomic fact…" bind:value={newMemText} />
              <button type="submit" class="btn-solid">Add</button>
            </div>
          </form>
          {#if selectedAgent.memory.length === 0}
            <p class="empty-msg">No memory facts recorded.</p>
          {:else}
            <ul class="item-list">
              {#each selectedAgent.memory as m (m.id)}
                <li class:off={m.stale}>
                  <div class="mem-body">
                    <div class="chip-row">
                      <span class="pill">{m.scope}</span>
                      {#if m.stale}<span class="pill warn">stale</span>{/if}
                      <span class="muted-sm">{m.source}</span>
                    </div>
                    <p>{m.text}</p>
                  </div>
                  <div class="row-acts">
                    <button type="button" class="btn-xs" onclick={() => toggleMemoryStale(m.id)}>
                      {m.stale ? "Fresh" : "Stale"}
                    </button>
                    <button type="button" class="x-btn" aria-label="Delete memory" onclick={() => removeMemory(m.id)}>✕</button>
                  </div>
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      {:else if activeDetailTab === "lessons"}
        <section class="card">
          <h2>Lessons (Append-Only)</h2>
          <p class="muted-note">Only Promoted lessons enter the compiled system prompt. Score remains "not measured" until verified.</p>
          <form class="add-box" onsubmit={addLesson}>
            <div class="add-row">
              <input type="text" required placeholder="Lesson title" bind:value={newLessonTitle} />
              <select bind:value={newLessonGate} aria-label="Trigger gate">
                <option value="Format Gate">Format Gate</option>
                <option value="Truth Gate">Truth Gate</option>
                <option value="Negative Gate">Negative Gate</option>
                <option value="Budget Gate">Budget Gate</option>
                <option value="Regression Gate">Regression Gate</option>
              </select>
            </div>
            <div class="inline-add">
              <input type="text" required placeholder="Operational takeaway rule…" bind:value={newLessonRule} />
              <button type="submit" class="btn-solid">Add candidate</button>
            </div>
          </form>
          {#if selectedAgent.lessons.length === 0}
            <p class="empty-msg">No lessons yet (0 promoted · score: not measured).</p>
          {:else}
            <ul class="lesson-list">
              {#each selectedAgent.lessons as l (l.id)}
                <li>
                  <div class="chip-row">
                    <span class="pill mono">v{l.version}</span>
                    <span class="pill" class:ok={l.status === "promoted"} class:warn={l.status === "quarantined"}>{l.status}</span>
                    <span class="pill">{l.gate}</span>
                    <strong>{l.title}</strong>
                  </div>
                  <p class="muted-note">{l.rule}</p>
                  <div class="row-acts">
                    <button type="button" class="btn-xs" disabled={l.status === "promoted"} onclick={() => setLessonStatus(l.id, "promoted")}>Promote</button>
                    <button type="button" class="btn-xs" disabled={l.status === "quarantined"} onclick={() => setLessonStatus(l.id, "quarantined")}>Quarantine</button>
                    <button type="button" class="btn-xs" disabled={l.status === "retired"} onclick={() => setLessonStatus(l.id, "retired")}>Retire</button>
                  </div>
                </li>
              {/each}
            </ul>
          {/if}
        </section>
      {:else if activeDetailTab === "training"}
        <section class="card">
          <h2>Training State</h2>
          <p class="muted-note">Model weights on <code class="mono">subq-savant-1.4</code> do not change. Training evolves prompt, rules, memory, and promoted lessons under mechanical + regression gates.</p>
          <div class="train-grid">
            <label class="field">
              <span>Status</span>
              <select
                value={selectedAgent.trainingStatus}
                onchange={(e) => setTrainingStatus((e.currentTarget as HTMLSelectElement).value as AgentTrainingStatus)}
              >
                <option value="not started">not started</option>
                <option value="in training">in training</option>
                <option value="held at gate">held at gate</option>
                <option value="graduated">graduated</option>
                <option value="suspended">suspended</option>
              </select>
            </label>
            <div class="ekpi"><span>Last evaluation score</span><b>{selectedAgent.scoreLabel}</b></div>
            <div class="ekpi"><span>Promoted lessons</span><b>{promotedCount} / {selectedAgent.lessons.length}</b></div>
          </div>
        </section>
      {:else if activeDetailTab === "prompt"}
        <div class="panel-grid">
          <section class="card preview-pane">
            <div class="card-top">
              <h2>System Prompt Preview</h2>
              <span class="muted-sm mono">~{livePromptTokens} tokens</span>
            </div>
            <pre class="prompt-pre">{livePrompt}</pre>
          </section>

          <section class="card chat-pane">
            <div class="card-top">
              <h2>Mock Test ({selectedAgent.displayName})</h2>
              <span class="pill">Engine not connected</span>
            </div>
            <div class="bot-log" role="log" aria-live="polite">
              {#if (mockLogs[selectedAgent.id] ?? []).length === 0}
                <p class="empty-msg">Send a test prompt to preview mock harness routing for {selectedAgent.displayName}.</p>
              {:else}
                {#each mockLogs[selectedAgent.id] ?? [] as msg (msg.id)}
                  <article class="bmsg" class:user={msg.sender === "user"}>
                    <strong>{msg.sender === "user" ? "You" : selectedAgent.displayName}</strong>
                    <p>{msg.text}</p>
                  </article>
                {/each}
              {/if}
            </div>
            <form class="inline-add" onsubmit={sendMockChat}>
              <input type="text" required placeholder={`Test ${selectedAgent.displayName}…`} bind:value={mockDraft} />
              <button type="submit" class="btn-solid">Send</button>
            </form>
          </section>
        </div>
      {/if}
    </div>
  {:else}
    <div class="sp-wrap">
      <header class="sp-head">
        <img
          src={consoleState.theme === "light" ? "/logo/cubelogo-light.png" : "/logo/cubelogo-night.png"}
          alt=""
        />
        <div>
          <h1>Agents & Orchestration</h1>
          <p>24 model profiles, 4 core bots, and the 6.4 Orchestrator on <code class="mono">subq-savant-1.4</code>.</p>
        </div>
      </header>

      <div class="tabs" role="tablist" aria-label="Agent catalog sections">
        {#each TOP_TABS as t (t.id)}
          <button
            type="button"
            role="tab"
            class="tab"
            class:on={activeTopTab === t.id}
            aria-selected={activeTopTab === t.id}
            onclick={() => (activeTopTab = t.id)}
          >
            {t.label}
          </button>
        {/each}
      </div>

      {#if activeTopTab === "orchestrator"}
        <section class="card">
          <div class="card-top">
            <div>
              <h2>Active Orchestrator (6.4 Only)</h2>
              <p class="muted-note">{ORCHESTRATOR_LOCK_MESSAGE}. Select any 6.4 profile to inspect its delegated subagents.</p>
            </div>
            {#if orchestratorController}
              <button type="button" class="btn-ghost" onclick={() => openDetail(orchestratorController.id)}>
                Orchestrator rules
              </button>
            {/if}
          </div>

          {#if lockNotice}
            <p class="lock-alert" role="status">{lockNotice}</p>
          {/if}

          <div class="orch-grid">
            {#each eligibleOrchestrators as item (item.id)}
              {@const isActive = activeOrchestrator?.id === item.id}
              <div class="orch-card" class:selected={isActive}>
                <button type="button" class="orch-select" onclick={() => pickOrchestrator(item)}>
                  <span class="mono strong">{item.displayName}</span>
                  <span class="pill">{item.area === "work" ? "Work" : "Chat"}</span>
                </button>
                <button type="button" class="btn-xs" onclick={() => openDetail(item.id)}>Details</button>
              </div>
            {/each}
          </div>
        </section>

        {#if activeOrchestrator}
          <section class="card">
            <div class="card-top">
              <h2>Delegated Subagents for <span class="mono">{activeOrchestrator.displayName}</span></h2>
              <button type="button" class="btn-xs" onclick={() => openDetail(activeOrchestrator.id)}>
                Open {activeOrchestrator.displayName}
              </button>
            </div>
            {#if delegatedSubagents.length === 0}
              <p class="empty-msg">Single-call envelope (0 delegated subagents).</p>
            {:else}
              <div class="sub-grid">
                {#each delegatedSubagents as sub (sub.id)}
                  <button type="button" class="name-card" onclick={() => openDetail(sub.id)}>
                    <span class="mono strong">{sub.displayName}</span>
                    <span class="muted-sm">{sub.tier} · {sub.area === "work" ? "Work" : "Chat"}</span>
                  </button>
                {/each}
              </div>
            {/if}
          </section>
        {/if}

        <section class="card">
          <div class="card-top">
            <h2>Locked from Orchestration (6.3 / 6.2 / 6.1)</h2>
            <span class="pill">{ORCHESTRATOR_LOCK_MESSAGE}</span>
          </div>
          <div class="locked-grid">
            {#each lockedProfiles as item (item.id)}
              <div class="locked-card" title={ORCHESTRATOR_LOCK_MESSAGE}>
                <span class="mono">{item.displayName}</span>
                <span class="lock-tag">Locked · {ORCHESTRATOR_LOCK_MESSAGE}</span>
              </div>
            {/each}
          </div>
        </section>
      {:else if activeTopTab === "subagents"}
        <div class="tier-stack">
          {#each subagentsByTier as group (group.tier)}
            <section class="card">
              <div class="card-top">
                <h2 class="mono">{group.tier}</h2>
                <span class="muted-sm">{group.items.length} models</span>
              </div>
              <div class="sub-grid">
                {#each group.items as item (item.id)}
                  <button type="button" class="name-card" onclick={() => openDetail(item.id)}>
                    <span class="mono strong">{item.displayName}</span>
                    <span class="muted-sm">{item.area === "work" ? "Work" : "Chat"}</span>
                  </button>
                {/each}
              </div>
            </section>
          {/each}
        </div>
      {:else if activeTopTab === "bots"}
        <section class="bot-grid">
          {#each coreBots as bot (bot.id)}
            {@const promoted = bot.lessons.filter((l) => l.status === "promoted").length}
            <article class="bot-card">
              <div class="bot-top">
                <div class="avatar" aria-hidden="true">{bot.displayName[0]}</div>
                <div class="bot-id">
                  <h2>{bot.displayName}</h2>
                  <span class="muted-sm">{bot.tier}</span>
                </div>
                <span class="pill">{bot.trainingStatus}</span>
              </div>
              <dl class="bot-meta">
                <div><dt>Context</dt><dd class="mono">{fmt(bot.contextBudget)}</dd></div>
                <div><dt>Effort</dt><dd>{effortLabel(bot.effortDefault)}</dd></div>
                <div><dt>Lessons</dt><dd>{promoted} / {bot.lessons.length}</dd></div>
                <div><dt>Score</dt><dd>{bot.scoreLabel}</dd></div>
              </dl>
              <div class="bot-actions">
                <button type="button" class="btn-solid" onclick={() => openDetail(bot.id, "prompt")}>Chat & prompt</button>
                <button type="button" class="btn-ghost" onclick={() => openDetail(bot.id, "character")}>Details</button>
              </div>
            </article>
          {/each}
        </section>
      {:else if activeTopTab === "all"}
        <section class="card">
          <div class="card-top">
            <h2>All Models <small class="muted-sm">{sortedProfiles.length} / 24</small></h2>
            <input
              class="tbl-search"
              type="search"
              placeholder="Filter models…"
              bind:value={tableSearch}
              aria-label="Filter models"
            />
          </div>
          <div class="tbl-scroll">
            <table class="tbl">
              <thead>
                <tr>
                  <th><button type="button" onclick={() => sortTableBy("displayName")}>Model {sortKey === "displayName" ? (sortDir === 1 ? "▲" : "▼") : ""}</button></th>
                  <th><button type="button" onclick={() => sortTableBy("tier")}>Tier {sortKey === "tier" ? (sortDir === 1 ? "▲" : "▼") : ""}</button></th>
                  <th><button type="button" onclick={() => sortTableBy("area")}>Area {sortKey === "area" ? (sortDir === 1 ? "▲" : "▼") : ""}</button></th>
                  <th class="n"><button type="button" onclick={() => sortTableBy("contextBudget")}>Context {sortKey === "contextBudget" ? (sortDir === 1 ? "▲" : "▼") : ""}</button></th>
                  <th><button type="button" onclick={() => sortTableBy("canOrchestrate")}>Orchestrator {sortKey === "canOrchestrate" ? (sortDir === 1 ? "▲" : "▼") : ""}</button></th>
                  <th><button type="button" onclick={() => sortTableBy("effortDefault")}>Effort {sortKey === "effortDefault" ? (sortDir === 1 ? "▲" : "▼") : ""}</button></th>
                  <th>Training</th>
                </tr>
              </thead>
              <tbody>
                {#each sortedProfiles as row (row.id)}
                  <tr onclick={() => openDetail(row.id)}>
                    <td class="mono strong">{row.displayName}</td>
                    <td class="mono">{row.tier}</td>
                    <td>{row.area === "work" ? "Work" : "Chat"}</td>
                    <td class="n mono">{fmt(row.contextBudget)}</td>
                    <td>{row.canOrchestrate ? "Allowed (6.4)" : "Locked"}</td>
                    <td>{effortLabel(row.effortDefault)}</td>
                    <td class="muted-sm">{row.trainingStatus} · {row.scoreLabel}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        </section>
      {/if}
    </div>
  {/if}
</div>

<style>
  .sp { min-height: 100%; background: var(--bg); color: var(--text); padding: 24px 28px 36px; }
  .sp-wrap { max-width: 1080px; margin: 0 auto; display: grid; gap: 16px; }
  .sp-head { display: flex; align-items: center; gap: 12px; }
  .sp-head img { width: 40px; height: 40px; }
  .sp-head h1 { font-size: 22px; font-weight: 700; letter-spacing: -0.015em; }
  .sp-head p { font-size: 12.5px; color: var(--muted); margin-top: 2px; }

  .tabs { display: flex; gap: 4px; border-bottom: 1px solid var(--border); padding-bottom: 6px; flex-wrap: wrap; }
  .tab { height: 30px; padding: 0 12px; border: 1px solid transparent; border-radius: 8px; background: transparent; color: var(--muted); font-size: 12.5px; font-weight: 600; cursor: pointer; }
  .tab:hover { color: var(--text); background: var(--surface-hover); }
  .tab.on { background: var(--surface-active); color: var(--text); border-color: var(--border-strong); }

  .card { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 16px 18px; display: grid; gap: 12px; min-width: 0; }
  .card h2 { font-size: 14px; font-weight: 700; }
  .card h3 { font-size: 11.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin-top: 4px; }
  .card-top { display: flex; justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; }
  .strong { font-weight: 600; }
  .muted-note { font-size: 12px; color: var(--muted); }
  .muted-sm { font-size: 11px; color: var(--muted); }
  .empty-msg { font-size: 12.5px; color: var(--muted); text-align: center; padding: 16px 10px; }

  .btn-solid, .btn-ghost { height: 30px; padding: 0 12px; border-radius: 8px; font-size: 12px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 6px; white-space: nowrap; }
  .btn-solid { border: 1px solid var(--accent); background: var(--accent); color: var(--accent-fg); }
  .btn-solid:hover { background: var(--accent-hover); border-color: var(--accent-hover); }
  .btn-ghost { border: 1px solid var(--border); background: var(--surface); color: var(--text); }
  .btn-ghost:hover { background: var(--surface-hover); border-color: var(--border-strong); }
  .x-btn { border: 0; background: transparent; color: var(--muted); cursor: pointer; padding: 2px 6px; border-radius: 5px; font-size: 12px; }
  .x-btn:hover { background: var(--err-soft); color: var(--err); }

  .pill, .pill-btn { display: inline-flex; align-items: center; padding: 2px 8px; border-radius: 999px; border: 1px solid var(--border); background: var(--bg-subtle); color: var(--text-secondary); font-size: 11px; font-weight: 600; }
  .pill-btn { cursor: pointer; }
  .pill-btn:hover { border-color: var(--border-strong); color: var(--text); }
  .pill.ok { border-color: var(--ok); color: var(--ok); }
  .pill.warn { border-color: var(--warn); color: var(--warn); }
  .lock-alert { padding: 8px 10px; border-radius: 8px; border: 1px solid var(--warn); background: var(--warn-soft); color: var(--warn); font-size: 12px; }

  /* Orchestrator tab */
  .orch-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 10px; }
  .orch-card { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border: 1px solid var(--border); border-radius: 10px; background: var(--bg-subtle); }
  .orch-card.selected { border-color: var(--text); background: var(--surface-active); }
  .orch-select { flex: 1; min-width: 0; border: 0; background: transparent; color: var(--text); display: flex; align-items: center; justify-content: space-between; gap: 8px; cursor: pointer; text-align: left; padding: 2px 0; }
  .sub-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 8px; }
  .name-card { display: flex; justify-content: space-between; align-items: center; gap: 8px; padding: 10px 12px; border: 1px solid var(--border); border-radius: 9px; background: var(--bg-subtle); color: var(--text); cursor: pointer; text-align: left; }
  .name-card:hover { background: var(--surface-hover); border-color: var(--border-strong); }
  .locked-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 8px; }
  .locked-card { display: flex; flex-direction: column; gap: 3px; padding: 9px 11px; border: 1px dashed var(--border); border-radius: 9px; background: var(--bg); color: var(--muted); opacity: 0.65; cursor: not-allowed; font-size: 12px; }
  .lock-tag { font-size: 10.5px; color: var(--muted); }

  /* Subagents & Bots */
  .tier-stack { display: grid; gap: 12px; }
  .bot-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 12px; }
  .bot-card { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 14px; display: flex; flex-direction: column; gap: 12px; }
  .bot-top { display: flex; align-items: center; gap: 10px; }
  .avatar { width: 40px; height: 40px; border-radius: 10px; background: var(--text); color: var(--bg); display: grid; place-items: center; font-size: 18px; font-weight: 800; flex: none; }
  .avatar.lg { width: 48px; height: 48px; font-size: 21px; }
  .bot-id { flex: 1; min-width: 0; }
  .bot-id h2 { font-size: 15px; font-weight: 700; }
  .bot-meta { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin: 0; padding-top: 8px; border-top: 1px solid var(--border); }
  .bot-meta dt { font-size: 10.5px; color: var(--muted); }
  .bot-meta dd { margin: 0; font-size: 12px; font-weight: 500; }
  .bot-actions { display: flex; gap: 8px; margin-top: auto; }
  .bot-actions button { flex: 1; }

  /* All models table */
  .tbl-search { height: 30px; width: 220px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); color: var(--text); padding: 0 10px; font-size: 12px; }
  .tbl-scroll { overflow-x: auto; }
  .tbl { width: 100%; border-collapse: collapse; font-size: 12.5px; }
  .tbl th { text-align: left; font-size: 11px; color: var(--muted); padding: 7px 10px; border-bottom: 1px solid var(--border); white-space: nowrap; }
  .tbl th button { all: unset; cursor: pointer; font-weight: 600; }
  .tbl td { padding: 8px 10px; border-bottom: 1px solid var(--border); white-space: nowrap; }
  .tbl .n { text-align: right; font-variant-numeric: tabular-nums; }
  .tbl tbody tr { cursor: pointer; }
  .tbl tbody tr:hover td { background: var(--surface-hover); }

  /* Detail page */
  .detail-bar { display: flex; justify-content: space-between; align-items: center; gap: 10px; }
  .bar-right { display: flex; gap: 8px; }
  .hero { display: flex; align-items: center; gap: 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 16px 18px; }
  .hero-info { flex: 1; min-width: 0; display: grid; gap: 5px; }
  .hero-row { display: flex; align-items: center; gap: 7px; flex-wrap: wrap; }
  .hero-row h1 { font-size: 19px; font-weight: 700; }
  .hero-sub { font-size: 12.5px; color: var(--text-secondary); }
  .hero-meta { font-size: 11.5px; color: var(--muted); }

  .panel-grid { display: grid; grid-template-columns: 1.15fr 1fr; gap: 14px; align-items: start; }
  .form-grid { display: grid; gap: 10px; }
  .field { display: grid; gap: 4px; }
  .field span { font-size: 11.5px; font-weight: 600; color: var(--muted); }
  .field textarea, .field select, .inline-add input, .add-box input, .add-box select {
    width: 100%; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); color: var(--text); padding: 7px 10px; font-size: 12.5px;
  }
  .seg-row { display: inline-flex; gap: 3px; padding: 3px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg); width: fit-content; }
  .seg-row button { height: 26px; padding: 0 12px; border: 1px solid transparent; border-radius: 6px; background: transparent; color: var(--muted); font-size: 12px; font-weight: 600; cursor: pointer; }
  .seg-row button.on { background: var(--surface-active); color: var(--text); border-color: var(--border-strong); }
  .kv-list { display: grid; gap: 10px; margin: 0; }
  .kv-list dt { font-size: 11px; color: var(--muted); margin-bottom: 2px; }
  .kv-list dd { margin: 0; font-size: 12.5px; }
  .chip-row { display: flex; gap: 6px; flex-wrap: wrap; align-items: center; }

  .item-list, .skill-list, .lesson-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .item-list li, .skill-list li { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; padding: 8px 10px; border: 1px solid var(--border); border-radius: 8px; font-size: 12.5px; }
  .item-list li.off, .skill-list li.off { opacity: 0.55; }
  .skill-check { display: flex; align-items: flex-start; gap: 8px; cursor: pointer; flex: 1; }
  .skill-check p { font-size: 12px; color: var(--muted); margin-top: 2px; }
  .mem-body { display: grid; gap: 4px; min-width: 0; }
  .row-acts { display: flex; gap: 6px; align-items: center; flex: none; }
  .inline-add { display: flex; gap: 8px; }
  .add-box { display: grid; gap: 8px; padding: 10px 12px; border: 1px solid var(--border); border-radius: 10px; background: var(--bg-subtle); }
  .add-row { display: grid; grid-template-columns: 1fr 160px; gap: 8px; }
  .lesson-list li { padding: 10px 12px; border: 1px solid var(--border); border-radius: 9px; display: grid; gap: 6px; }
  .train-grid { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 10px; align-items: end; }
  .ekpi { border: 1px solid var(--border); border-radius: 9px; padding: 9px 11px; background: var(--bg-subtle); display: grid; gap: 3px; }
  .ekpi span { font-size: 11px; color: var(--muted); }
  .ekpi b { font-size: 13.5px; font-weight: 700; }

  .preview-pane, .chat-pane { max-height: 540px; display: flex; flex-direction: column; }
  .prompt-pre { margin: 0; flex: 1; overflow: auto; padding: 10px 12px; border-radius: 8px; border: 1px solid var(--border); background: var(--bg); color: var(--text-secondary); font-family: var(--font-mono); font-size: 11.5px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; }
  .bot-log { flex: 1; min-height: 240px; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding: 6px 0; }
  .bmsg { max-width: 92%; padding: 8px 10px; border-radius: 8px; border: 1px solid var(--border); background: var(--bg-subtle); align-self: flex-start; font-size: 12.5px; }
  .bmsg.user { align-self: flex-end; background: var(--surface-active); border-color: var(--border-strong); }
  .bmsg p { white-space: pre-wrap; margin-top: 3px; }

  @media (max-width: 960px) {
    .panel-grid, .train-grid, .add-row { grid-template-columns: 1fr; }
  }
  .how { display: grid; gap: 12px; font-size: 13px; line-height: 1.55; }
  .how-tr { color: var(--muted); }
</style>
