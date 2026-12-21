"""Whole-repository demo: give SubQ Savant 1.4 every text file of this repository in one request.

Three questions need facts from files that are far apart. The correct answers are
computed from the files themselves, so the check stays right when the code changes.
The API key is read from the keyring and never printed.

Run from the repository root: python3 benchmarks/whole_repo_demo.py
"""
import json
import re
import subprocess
import sys
import time
import urllib.request
from pathlib import Path


def repo_text():
    files = subprocess.run(["git", "ls-files"], capture_output=True, text=True, check=True).stdout.split("\n")
    parts = []
    for name in files:
        path = Path(name)
        if not name or not path.is_file():
            continue
        raw = path.read_bytes()
        if b"\x00" in raw[:4000]:
            continue
        try:
            parts.append(f"=== FILE: {name} ===\n{raw.decode('utf-8')}")
        except UnicodeDecodeError:
            continue
    return "\n\n".join(parts), len(parts)


def truths():
    playbook = Path("konsol-app/harness-core/src/playbook.rs").read_text()
    block = playbook[playbook.index("pub const METHOD_AGENTS"):]
    block = block[:block.index("];")]
    agents = len(re.findall(r'"SUB-Q|METHOD_AGENT,', block))
    limit = re.search(r"DEFAULT_MAX_TOKENS: u32 = ([\d_]+)", Path("cli/src/api.rs").read_text()).group(1).replace("_", "")
    method = next(p.name for p in sorted(Path("konsol-app/shared/methods").glob("*.md")) if "Error rules are rules too" in p.read_text())
    return {"1": str(agents), "2": limit, "3": method}


QUESTIONS = [
    "How many agents does the constant METHOD_AGENTS list in konsol-app/harness-core/src/playbook.rs? Answer with a number.",
    "What value does DEFAULT_MAX_TOKENS have in cli/src/api.rs? Answer with the digits only, no separators.",
    "Which file in konsol-app/shared/methods contains the sentence that starts with 'Error rules are rules too'? Answer with the file name only.",
]


def main():
    key = subprocess.run(["secret-tool", "lookup", "service", "savant-harness", "account", "subq"],
                         capture_output=True, text=True).stdout.strip()
    if not key:
        raise SystemExit("no key in the keyring")
    text, count = repo_text()
    numbered = "\n".join(f"{i + 1}. {q}" for i, q in enumerate(QUESTIONS))
    prompt = (f"{text}\n\nAnswer from the repository above. Reply with JSON only: an object mapping the "
              f"question number to the answer, with no extra words.\n{numbered}")
    body = json.dumps({"model": "subq-savant-1.4", "reasoning_effort": "high", "max_tokens": 4000,
                       "messages": [{"role": "user", "content": prompt}]}).encode()
    request = urllib.request.Request("https://api.subq.ai/v1/chat/completions", data=body,
                                     headers={"Authorization": "Bearer " + key, "Content-Type": "application/json",
                                              "User-Agent": "savant-harness"})
    started = time.time()
    with urllib.request.urlopen(request, timeout=900) as response:
        reply = json.load(response)
    answer = reply["choices"][0]["message"]["content"]
    found = json.loads(answer[answer.index("{"):answer.rindex("}") + 1])
    truth = truths()
    right = {n: str(found.get(n, "")).strip() == t for n, t in truth.items()}
    row = {"files": count, "prompt_tokens": reply["usage"]["prompt_tokens"], "effort": "high",
           "correct": sum(right.values()), "questions": len(right), "answers": found, "expected": truth,
           "seconds": round(time.time() - started, 1)}
    print(json.dumps(row))
    return row


if __name__ == "__main__":
    row = main()
    if "--save" in sys.argv:
        with open("benchmarks/whole-repo-results.jsonl", "a") as f:
            f.write(json.dumps(row) + "\n")
