"""The gliding page alone, with (7) and without (39) its shadow, twice each."""
import time

from measure import APP, adb, app_frames, flinger, shell

for mask in (7, 39, 7, 39):
    shell(f"setprop debug.clove.fixes {mask}; am force-stop {APP}; am start -W -n {APP}/dev.gpui.mobile.GpuiActivity")
    time.sleep(4)
    shell("dumpsys SurfaceFlinger --timestats -enable -clear")
    adb("logcat", "-c")
    shell("for i in $(seq 20); do input tap 94 176; sleep 0.6; input tap 860 176; sleep 0.6; done")
    dump = shell("dumpsys SurfaceFlinger --timestats -dump")
    app = app_frames(adb("logcat", "-d", "-v", "monotonic", "-s", "clove-spike:I"))
    print(mask, flinger(dump, APP), {k: app[k] for k in ("frames", "work_p50", "work_p95", "layout_p50", "gap_over_33")})
