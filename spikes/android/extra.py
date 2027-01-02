"""The gliding page and the memory after five minutes of scrolling."""
import time

from measure import APP, FLINGS, OUT, adb, app_frames, flinger, shell


def memory():
    dump = shell(f"dumpsys meminfo {APP}")
    wanted = ("TOTAL PSS:", "Native Heap:", "Graphics:")
    return [" ".join(line.split()) for line in dump.splitlines() if line.strip().startswith(wanted)]


shell(f"setprop debug.clove.fixes 7; am force-stop {APP}; am start -W -n {APP}/dev.gpui.mobile.GpuiActivity")
time.sleep(4)
shell("dumpsys SurfaceFlinger --timestats -enable -clear")
adb("logcat", "-c")
# Twenty times open and shut; the button glides 292 dp with the page.
shell("for i in $(seq 20); do input tap 94 176; sleep 0.6; input tap 860 176; sleep 0.6; done")
dump = shell("dumpsys SurfaceFlinger --timestats -dump")
print("glide", flinger(dump, APP))
print("glide app", app_frames(adb("logcat", "-d", "-v", "monotonic", "-s", "clove-spike:I")))
print("memory before", memory())
start = time.time()
while time.time() - start < 300:
    shell(FLINGS)
print("memory after 5 min", memory())
print(shell("dumpsys window | grep mCurrentFocus").strip())
