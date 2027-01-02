"""Measures scrolling on the phone: the same flings, frame times of the app and of SurfaceFlinger.

python measure.py app <mask> [runs]   the test app with these fixes (see gpui-mobile trial.rs)
python measure.py reference [runs]    the list of all apps in Android's own settings
"""
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ADB = os.path.join(os.environ["LOCALAPPDATA"], "Android", "Sdk", "platform-tools", "adb.exe")
APP = "dev.clovemail.spike"
# Ten seconds: four flings down the list and four back, one each 1.2 s.
FLINGS = ("for d in 1 1 1 1 0 0 0 0; do if [ $d = 1 ]; then input swipe 540 1700 540 700 120; "
          "else input swipe 540 700 540 1700 120; fi; sleep 1.1; done")
OUT = Path(__file__).resolve().parent / "results"


def adb(*args):
    return subprocess.run([ADB, *args], capture_output=True, encoding="utf8", errors="replace", check=True).stdout


def shell(command):
    return adb("shell", command)


def conditions():
    display = shell("dumpsys display | grep -m1 -E 'mActiveRenderFrameRate'; dumpsys display | grep -m1 mActiveModeId")
    return {
        "display": " ".join(display.split()),
        "battery_saver": shell("settings get global low_power").strip(),
        "motion_smoothness": shell("settings get secure refresh_rate_mode").strip(),
        "battery_temp_tenths": re.search(r"temperature: (\d+)", shell("dumpsys battery 2>/dev/null || true")).group(1),
    }


def share(values, test):
    return round(100 * sum(1 for v in values if test(v)) / len(values), 2) if values else None


def app_frames(log):
    """Frames of the app's own log: vsync in ns, start, draw and end in us after it."""
    frames, period = [], 0
    for line in log.splitlines():
        found = re.search(r"\bf (\d+) (\d+) ([\d,;-]+)$", line)
        if found:
            period = int(found.group(2))
            frames += [tuple(map(int, f.split(","))) for f in found.group(3).split(";")]
    ends = [v / 1000 + e for v, _, _, e in frames]
    gaps = [(b - a) / 1000 for a, b in zip(ends, ends[1:]) if b - a < 100_000]
    work = sorted((e - s) / 1000 for _, s, _, e in frames)
    build = sorted((d - s) / 1000 for _, s, d, _ in frames)
    pick = lambda values, p: round(values[min(len(values) - 1, int(len(values) * p))], 2) if values else None
    return {
        "frames": len(frames), "period_us": period,
        "gap_within_one_120": share(gaps, lambda g: g < 12.5), "gap_over_16.7": share(gaps, lambda g: g > 17.5),
        "gap_over_33": share(gaps, lambda g: g > 34),
        "work_p50": pick(work, .5), "work_p95": pick(work, .95), "work_p99": pick(work, .99),
        "layout_p50": pick(build, .5), "layout_p95": pick(build, .95),
    }


def flinger(dump, package):
    """The present-to-present histogram of the app's layer; gaps of 100 ms and more are pauses."""
    buckets = {}
    for block in dump.split("layerName = ")[1:]:
        if package not in block.split("\n", 1)[0]:
            continue
        found = re.search(r"present2present histogram is as below:\s*\n(.*)", block)
        if found:
            for ms, count in re.findall(r"(\d+)ms=(\d+)", found.group(1)):
                buckets[int(ms)] = buckets.get(int(ms), 0) + int(count)
    values = [ms for ms, count in buckets.items() if ms < 100 for _ in range(count)]
    return {
        "frames": len(values), "within_one_120": share(values, lambda v: v <= 11),
        "within_60": share(values, lambda v: v <= 17), "over_16.7": share(values, lambda v: v > 17),
        "over_33": share(values, lambda v: v > 34),
    }


def flings(runs, package):
    shell("dumpsys SurfaceFlinger --timestats -enable -clear")
    adb("logcat", "-c")
    during = None
    for run in range(runs):
        if run == 1:
            loop = subprocess.Popen([ADB, "shell", FLINGS], stdout=subprocess.DEVNULL)
            time.sleep(3)
            during = conditions()
            loop.wait()
        else:
            shell(FLINGS)
    dump = shell("dumpsys SurfaceFlinger --timestats -dump")
    shell("dumpsys SurfaceFlinger --timestats -disable")
    log = adb("logcat", "-d", "-v", "monotonic", "-s", "clove-spike:I")
    focus = shell("dumpsys window | grep mCurrentFocus")
    if package not in focus:
        sys.exit(f"{package} was not in front: {focus.strip()}")
    return {"conditions": during or conditions(), "surfaceflinger": flinger(dump, package)}, log, dump


def main():
    OUT.mkdir(exist_ok=True)
    if sys.argv[1] == "reference":
        runs = int(sys.argv[2]) if len(sys.argv) > 2 else 5
        shell("am start -W -a android.settings.MANAGE_ALL_APPLICATIONS_SETTINGS")
        time.sleep(4)
        result, _, dump = flings(runs, "com.android.settings")
        name = "reference"
    else:
        mask, runs = int(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 5
        shell(f"setprop debug.clove.fixes {mask}; am force-stop {APP}; am start -W -n {APP}/dev.gpui.mobile.GpuiActivity")
        time.sleep(4)
        result, log, dump = flings(runs, APP)
        result["app"] = app_frames(log)
        (OUT / f"fixes-{mask}-log.txt").write_text(log, encoding="utf8")
        name = f"fixes-{mask}"
    (OUT / f"{name}.json").write_text(json.dumps(result, indent=1), encoding="utf8")
    (OUT / f"{name}-flinger.txt").write_text(dump, encoding="utf8")
    print(name, json.dumps(result))


if __name__ == "__main__":
    main()
