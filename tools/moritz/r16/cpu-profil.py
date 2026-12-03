"""Rechenzeit je Funktion aus zwei kumulativen folded-Dateien des Stichproben-Profilers (B - A), OHNE Wartezeiten.

python cpu-profil.py A.folded B.folded [N] [FILTER]

Ein Stack zaehlt als "wartet", wenn sein innerster Rahmen ein Warte-Aufruf des Systems ist (ZwWaitFor..., NtWait...,
NtDelayExecution, NtYieldExecution, RtlWaitOnAddress, GetQueuedCompletionStatus ...). Alles andere zaehlt als
rechnend. Ausgabe in Prozent der RECHNENDEN Stichproben: eigene Zeit (innerster Rahmen) und Zeit irgendwo auf dem
Stack. FILTER: nur Stacks, die diesen Text enthalten.
"""
import sys
from collections import Counter

WAITS = ("ZwWaitFor", "NtWaitFor", "NtDelayExecution", "NtYieldExecution", "RtlWaitOnAddress", "ZwRemoveIoCompletion",
         "NtRemoveIoCompletion", "ZwSignalAndWait", "NtSignalAndWait", "ZwWaitHighEventPair", "NtUserMsgWait",
         "ZwReplyWaitReceivePort", "NtReplyWaitReceivePort", "WaitForAlertByThreadId", "ZwWaitForWorkViaWorkerFactory",
         "NtWaitForWorkViaWorkerFactory", "ZwDelayExecution", "ZwYieldExecution")


def load(path):
    stacks = Counter()
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            stack, _, n = line.rstrip("\n").rpartition(" ")
            try:
                stacks[stack] += int(n)
            except ValueError:
                pass
    return stacks


a, b = load(sys.argv[1]), load(sys.argv[2])
top = int(sys.argv[3]) if len(sys.argv) > 3 else 30
only = sys.argv[4] if len(sys.argv) > 4 else ""
b.subtract(a)
total = run = 0
incl, self_ = Counter(), Counter()
for stack, n in b.items():
    if n <= 0 or (only and only not in stack):
        continue
    total += n
    frames = stack.split(";")
    if any(w in frames[-1] for w in WAITS):
        continue
    run += n
    self_[frames[-1]] += n
    for f in set(frames):
        incl[f] += n
short = lambda f: f.replace("victory_gpu::", "").replace("victory_hle::", "hle::")[:110]
print(f"Stichproben {total}, davon rechnend {run} ({100 * run / max(total, 1):.0f} %)")
print("-- eigene Zeit:")
for f, n in self_.most_common(top):
    print(f"{100 * n / max(run, 1):5.1f} %  {short(f)}")
print("-- irgendwo auf dem Stack:")
for f, n in incl.most_common(top + 25):
    print(f"{100 * n / max(run, 1):5.1f} %  {short(f)}")
