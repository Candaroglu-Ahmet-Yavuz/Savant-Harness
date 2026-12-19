<script lang="ts">
  import { consoleState } from "../lib/store.svelte";

  // 6 greetings, one per 4-hour slot of the day.
  const BY_SLOT = [
    "Good night. Burning the midnight oil? Let's make it count.", // 00:00–04:00
    "Good morning. An early start — what's first on the list?",   // 04:00–08:00
    "Good morning. What shall we build today?",                   // 08:00–12:00
    "Good afternoon. Let's turn ideas into progress.",            // 12:00–16:00
    "Good evening. What's on your mind?",                         // 16:00–20:00
    "Good night. One last task before the day ends?",             // 20:00–24:00
  ];
  // 4 greetings for any time of day.
  const ANYTIME = [
    "One engine, twelve minds. Where do we start?",
    "Bring me a problem worth solving.",
    "Ready when you are. What's the task?",
    "Ask boldly. Evidence first, answers second.",
  ];
  const slot = Math.floor(new Date().getHours() / 4);
  const pick = BY_SLOT[slot];
  const extra = ANYTIME[Math.floor(Math.random() * ANYTIME.length)];
  const SUB = {
    chat: "Ask, explore, decide — 12 SubQ profiles, one engine.",
    work: "Describe the task. The orchestrator plans, the sub-agents deliver.",
  };
</script>

<div class="greet">
  <h1>{pick}</h1>
  <p class="extra">{extra}</p>
  <p>{consoleState.area === "work" ? SUB.work : SUB.chat}</p>
</div>

<style>
  .greet { text-align: center; margin-top: 14px; display: grid; gap: 6px; }
  .greet h1 { font-size: 26px; font-weight: 600; letter-spacing: -0.01em; color: var(--text); text-shadow: 0 1px 12px color-mix(in srgb, var(--bg) 70%, transparent); }
  .greet p { font-size: 13.5px; color: var(--muted); }
  .greet .extra { color: var(--text); opacity: .8; font-size: 15px; }
</style>
