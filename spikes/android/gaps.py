"""Sorts the long gaps between frames: at the start of a swipe (the finger rests, nothing
moves) or while the list is moving."""
import re
import sys

log = open(sys.argv[1], encoding="utf8").read()
frames, lifts = [], []
for line in log.splitlines():
    stamp = re.match(r"\s*(\d+\.\d+)", line)
    found = re.search(r"\bf \d+ \d+ ([\d,;-]+)$", line)
    if found:
        frames += [tuple(map(int, f.split(","))) for f in found.group(1).split(";")]
    elif stamp and re.search(r"touch \d+ events", line):
        lifts.append(float(stamp.group(1)))
ends = [v / 1e9 + e / 1e6 for v, _, _, e in frames]
for limit in (17.5, 34):
    long = [(a, (b - a) * 1000) for a, b in zip(ends, ends[1:]) if limit < (b - a) * 1000 < 100]
    # A swipe lasts 120 ms and ends with the lift.
    start = [g for a, g in long if any(-0.2 < a - up < 0.03 for up in lifts)]
    print(f"over {limit} ms: {len(long)}, at the start of a swipe {len(start)}, while moving {len(long) - len(start)}")
    print("   moving:", sorted((round(g) for a, g in long if not any(-0.2 < a - up < 0.03 for up in lifts)), reverse=True)[:12])
print("swipes:", len(lifts), "frames:", len(frames))
