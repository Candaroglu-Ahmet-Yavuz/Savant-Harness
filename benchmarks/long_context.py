"""Long-document test for SubQ Savant: a random archive with facts hidden in it.

Every run builds new data from the seed, so nothing can be memorised. Answers
are exact strings. The API key is read from the keyring and never printed.
"""
import json
import random
import subprocess
import sys
import time
import urllib.request

SYLLABLES = ["ba", "ce", "di", "fo", "gu", "ka", "le", "mi", "no", "pu", "ra", "se", "ti", "vo", "zu"]
NOTES = [
    "The weekly review found no change in the delivery schedule.",
    "Stock levels were counted and filed without remarks.",
    "The team moved the meeting to the smaller room.",
    "A routine check of the forklifts was completed.",
    "The supplier confirmed the usual shipping window.",
]


def name(rng, used):
    while True:
        word = "".join(rng.choice(SYLLABLES) for _ in range(3)).capitalize()
        if word not in used:
            used.add(word)
            return word


def build(tokens, seed):
    """An archive of about `tokens` tokens (4 characters each) and its questions."""
    rng = random.Random(seed)
    used = set()
    lines = []
    size = 0
    while size < tokens * 4:
        who = name(rng, used) if len(used) < 3000 else rng.choice(list(used))
        line = f"Log {len(lines):07d}: {rng.choice(NOTES)} Reference {rng.randrange(10**8):08d}, clerk {who}."
        lines.append(line)
        size += len(line) + 1
    facts, questions = [], []

    def place(position, text):
        facts.append((int(position * len(lines)), text))

    # single facts at different depths
    for i, depth in enumerate((0.03, 0.51, 0.97)):
        person, code = name(rng, used), f"{rng.randrange(10**6):06d}"
        place(depth, f"Note: the vault code of {person} is {code}.")
        questions.append((f"What is the vault code of {person}?", code))
    # two-step chains, the two halves far apart
    for i, (a, b) in enumerate(((0.12, 0.83), (0.91, 0.22), (0.64, 0.07))):
        person, boss, room = name(rng, used), name(rng, used), f"R{rng.randrange(100, 999)}"
        place(a, f"Note: {person} reports to {boss}.")
        place(b, f"Note: {boss} works in room {room}.")
        questions.append((f"In which room does the manager of {person} work?", room))
    # the latest value wins
    for item_depths in ((0.15, 0.48, 0.88), (0.30, 0.71, 0.79)):
        item = name(rng, used)
        values = rng.sample(range(100, 999), 3)
        for depth, value in zip(item_depths, values):
            place(depth, f"Note: the price of part {item} is now {value}.")
        questions.append((f"What is the current (latest) price of part {item}?", str(values[-1])))
    # counting across the whole archive
    tag = name(rng, used)
    count = rng.randrange(6, 12)
    for depth in sorted(rng.random() for _ in range(count)):
        place(depth, f"Note: a crate was stamped {tag}.")
    questions.append((f"How many notes say a crate was stamped {tag}?", str(count)))
    # the earliest of two events
    first, second = name(rng, used), name(rng, used)
    place(0.34, f"Note: truck {first} left the depot.")
    place(0.77, f"Note: truck {second} left the depot.")
    pair = [first, second]
    rng.shuffle(pair)
    questions.append((f"Which truck left the depot first according to the log order, {pair[0]} or {pair[1]}?", first))
    for offset, (index, text) in enumerate(sorted(facts)):
        lines.insert(index + offset, text)
    return "\n".join(lines), questions


def ask(key, archive, questions, effort):
    numbered = "\n".join(f"{i + 1}. {q}" for i, (q, _) in enumerate(questions))
    prompt = (f"{archive}\n\nAnswer from the archive above. Reply with JSON only: an object mapping "
              f"the question number to the answer, with no extra words.\n{numbered}")
    body = json.dumps({"model": "subq-savant-1.4", "reasoning_effort": effort, "max_tokens": 4000,
                       "messages": [{"role": "user", "content": prompt}]}).encode()
    request = urllib.request.Request("https://api.subq.ai/v1/chat/completions", data=body,
                                     headers={"Authorization": "Bearer " + key, "Content-Type": "application/json",
                                              "User-Agent": "savant-harness"})
    with urllib.request.urlopen(request, timeout=600) as response:
        return json.load(response)


def main():
    sizes = [int(s) for s in sys.argv[1:]] or [100_000, 500_000, 1_000_000]
    effort = "max"
    key = subprocess.run(["secret-tool", "lookup", "service", "savant-harness", "account", "subq"],
                         capture_output=True, text=True).stdout.strip()
    if not key:
        raise SystemExit("no key in the keyring")
    for size in sizes:
        seed = 20261220 + size
        archive, questions = build(size, seed)
        started = time.time()
        try:
            reply = ask(key, archive, questions, effort)
            text = reply["choices"][0]["message"]["content"]
            found = json.loads(text[text.index("{"):text.rindex("}") + 1])
            right = [str(found.get(str(i + 1), "")).strip() == answer for i, (_, answer) in enumerate(questions)]
            row = {"asked_tokens": size, "prompt_tokens": reply["usage"]["prompt_tokens"], "seed": seed, "effort": effort,
                   "correct": sum(right), "questions": len(right), "wrong": [i + 1 for i, ok in enumerate(right) if not ok],
                   "seconds": round(time.time() - started, 1)}
        except Exception as error:  # a size that cannot be run is a result too
            row = {"asked_tokens": size, "seed": seed, "error": f"{type(error).__name__}: {error}"[:200],
                   "seconds": round(time.time() - started, 1)}
        print(json.dumps(row), flush=True)


if __name__ == "__main__":
    main()
