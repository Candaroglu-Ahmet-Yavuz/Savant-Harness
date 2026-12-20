// SubQ Snap: the decision model each Work Zenith may consult. The model writes
// the questions, the app calls the Decisions API and prints Snap's numbers
// exactly as returned, then the model explains in its own words.
import type { ChatReply } from "./backend";

/** Which Snap each Zenith asks. */
export const SNAP_FOR: Record<string, string> = {
  "SUB-Q6.2-Zenith": "subq-snap-1.1",
  "SUB-Q6.3-Zenith": "subq-snap-1.2",
  "SUB-Q6.4-Zenith": "subq-snap-1.3",
};

export const MAX_SNAP_QUESTIONS = 8;

export function snapGuide(snap: string): string {
  return [
    `Decision model: SubQ Snap (${snap}).`,
    "This is the one exception to the no-tools rule. Snap returns calibrated probabilities for judgments. Use it when the user's question turns on a judgment: a yes/no gate, picking between named options, or rating on a scale (urgency, risk, fit, priority). Do not use it for facts, writing, code or open discussion; answer those yourself.",
    'To ask Snap, reply with ONLY this JSON and no other text: {"snap":{"state":"<the facts to judge>","questions":{"<name>":{...}}}}',
    'Question types ("type", "instructions" is the question, "criteria" is required):',
    '- noul, a yes/no gate: {"type":"noul","instructions":"Does the outage affect paying customers?","criteria":{"true":"customers cannot use the product","false":"only internal users"}}',
    '- choice, 2 or more named options: {"type":"choice","instructions":"Which team should act first?","criteria":{"operations":"servers and networks","support":null}}',
    '- score, 2 to 10 ordered levels, lowest first: {"type":"score","instructions":"How severe is it?","criteria":["cosmetic","degraded","down for some","down for all"]}',
    `Writing good questions: one judgment per question, split broad ones, ask related ones together (1 to ${MAX_SNAP_QUESTIONS}). "state" holds only the facts from the conversation that matter, stated neutrally: add no facts, no opinion of yours and no expected answer. Give every option or level a clear, distinct meaning. Write in the user's language.`,
    "Reading answers: noul is the probability of yes (0 to 1; near 0.5 is uncertain). choice gives the picked option, every option's probability and a confidence. score is a weighted level position (0 is the first level) and may fall between levels. Outputs can vary between calls and SubQ gives no official thresholds: when confidence is low, a noul is near 0.5 or a mistake would be costly, say so and advise a human check.",
    "After Snap answers, explain the result in plain words, give your own reasoning and say where you agree or disagree. The app already shows Snap's numbers, so never invent or change numbers.",
  ].join("\n");
}

export interface SnapQuestion {
  type: "noul" | "choice" | "score";
  instructions: string;
  criteria: unknown;
}

export interface SnapRequest {
  state: unknown;
  questions: Record<string, SnapQuestion>;
}

const isObject = (v: unknown): v is Record<string, unknown> =>
  typeof v === "object" && v !== null && !Array.isArray(v);

function validQuestion(q: unknown): q is SnapQuestion {
  if (!isObject(q) || typeof q.instructions !== "string" || !q.instructions.trim()) return false;
  const c = q.criteria;
  if (q.type === "noul") return isObject(c);
  if (q.type === "choice") return isObject(c) && Object.keys(c).length >= 2;
  if (q.type === "score") return Array.isArray(c) && c.length >= 2 && c.length <= 10;
  return false;
}

/** Null: a normal answer. "invalid": a Snap request the app cannot send. */
export function parseSnapRequest(reply: string): SnapRequest | "invalid" | null {
  let t = reply.trim();
  const fence = t.match(/^```[a-zA-Z]*\s*([\s\S]*?)\s*```$/);
  if (fence) t = fence[1].trim();
  if (!t.startsWith("{") || !/"snap"\s*:/.test(t)) return null;
  try {
    const snap = (JSON.parse(t) as { snap?: unknown }).snap;
    if (!isObject(snap) || !snap.state || !isObject(snap.questions)) return "invalid";
    const questions = Object.values(snap.questions);
    if (questions.length === 0 || questions.length > MAX_SNAP_QUESTIONS) return "invalid";
    if (!questions.every(validQuestion)) return "invalid";
    return { state: snap.state, questions: snap.questions as Record<string, SnapQuestion> };
  } catch {
    return "invalid";
  }
}

const percent = (p: unknown) => (typeof p === "number" ? `${(p * 100).toFixed(1)}%` : "?");

interface SnapAnswer {
  type?: string;
  noul?: number;
  choice?: string;
  score?: number;
  confidence?: number;
  probabilities?: Record<string, number>;
  legend?: Record<string, string>;
}

function answerLine(a: SnapAnswer): string {
  if (a.type === "noul") return `yes ${percent(a.noul)}`;
  if (a.type === "choice") {
    const all = Object.entries(a.probabilities ?? {})
      .sort((x, y) => y[1] - x[1])
      .map(([name, p]) => `${name} ${percent(p)}`)
      .join(", ");
    return `${a.choice} (${all}) · confidence ${percent(a.confidence)}`;
  }
  if (a.type === "score") {
    const top = Object.keys(a.legend ?? {}).length - 1;
    const nearest = a.legend?.[String(Math.round(a.score ?? 0))] ?? "";
    return `${(a.score ?? 0).toFixed(2)} of ${top} → "${nearest}" · confidence ${percent(a.confidence)}`;
  }
  return "no answer";
}

export function formatSnap(
  snap: string,
  request: SnapRequest,
  answers: Record<string, SnapAnswer>,
): string {
  const lines = Object.entries(request.questions).map(
    ([name, q]) => `• ${q.instructions}\n   ${answers[name] ? answerLine(answers[name]) : "no answer"}`,
  );
  return [`Snap decision (${snap})`, ...lines].join("\n");
}

function add(a: ChatReply, b: ChatReply): ChatReply {
  return {
    text: b.text,
    usage: {
      prompt: a.usage.prompt + b.usage.prompt,
      completion: a.usage.completion + b.usage.completion,
      cached: a.usage.cached + b.usage.cached,
      reasoning: a.usage.reasoning + b.usage.reasoning,
    },
    ms: a.ms + b.ms,
    files: [...(a.files ?? []), ...(b.files ?? [])],
    runs: [...a.runs, ...b.runs],
  };
}

type Turn = { role: string; content: string };

/**
 * Handles one reply from a Zenith: a normal answer is returned unchanged; a
 * Snap request is sent once, and the model then answers with the result.
 */
export async function answerWithSnap(input: {
  snap: string;
  first: ChatReply;
  history: Turn[];
  /** `prefix` is what to show ahead of the answer (Snap's numbers). */
  ask: (messages: Turn[], prefix: string) => Promise<ChatReply>;
  decide: (payload: string) => Promise<string>;
}): Promise<ChatReply> {
  const { snap, first, history, ask, decide } = input;
  const request = parseSnapRequest(first.text);
  if (request === null) return first;

  let block = "";
  let note: string;
  if (request === "invalid") {
    note = `That Snap request was not valid (1 to ${MAX_SNAP_QUESTIONS} questions, each with type, instructions and criteria). Answer my message directly in plain language, without JSON.`;
  } else {
    try {
      const raw = await decide(JSON.stringify(request));
      const answers = (JSON.parse(raw) as { answers?: Record<string, SnapAnswer> }).answers ?? {};
      block = formatSnap(snap, request, answers);
      note = `Snap results (JSON): ${JSON.stringify(answers)}\nNow answer my previous message in my language: explain the result and give your own reasoning. Do not ask Snap again, do not output JSON and do not repeat the numbers table.`;
    } catch (err) {
      const reason = err instanceof Error ? err.message : String(err);
      block = `Snap decision (${snap}) was not available: ${reason}`;
      note = "Snap is not available. Answer my previous message yourself in my language, without JSON, and do not guess probabilities.";
    }
  }

  const second = await ask(
    [...history, { role: "assistant", content: first.text }, { role: "user", content: note }],
    block ? `${block}\n\n` : "",
  );
  const explanation =
    parseSnapRequest(second.text) === null ? second.text : "The model did not add an explanation.";
  return { ...add(first, second), text: block ? `${block}\n\n${explanation}` : explanation };
}
