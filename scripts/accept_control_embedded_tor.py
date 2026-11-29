"""Exercise the real embedded Tor route on a disposable Android emulator."""
from __future__ import annotations

import json
import time

from accept_control_isolated_android_runtime import (
    EVIDENCE, adb, dump, find_by_scroll, launch_dashboard, locate,
    record_failure, tap, wait_for_browser,
)

VERIFIED = "Tor WebView exit verified · Restricted browser mode"


def snapshot():
    root = dump()
    text = [node.get("text", "") for node in root.iter("node")]
    state = [value for value in text if value.startswith("Tor") or "No direct fallback" in value]
    # The verified Tor Project page also contains a language form's "Go" button.
    # Match the native toolbar control's accessibility label.
    go = [node.get("enabled") == "true" for node in root.iter("node")
          if node.get("content-desc") == "Go" and node.get("class") == "android.widget.TextView"]
    return state, go


def await_tor(seconds, evidence):
    states = evidence.setdefault("observed_tor_states", [])
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        state, go = snapshot()
        for label in state:
            if label not in states:
                states.append(label)
        if VERIFIED in state:
            assert go == [True], "verified WebView did not enable navigation"
            return
        assert True not in go, "Tor enabled navigation before the official native and WebView proofs"
        if any("No direct fallback" in label for label in state):
            evidence["failed_closed_observed"] = True
            raise RuntimeError("Embedded Tor route held navigation: " + "; ".join(state))
        time.sleep(1.5)
    raise TimeoutError("Embedded Tor did not verify an actual route within the acceptance window")


def main():
    if adb("shell", "getprop", "ro.kernel.qemu").strip() != "1":
        raise RuntimeError("This Tor qualification is scoped to the disposable CI emulator")
    EVIDENCE.mkdir(exist_ok=True)
    evidence = {"real_tor_route_verified": False, "owner_phone_verified": False}
    try:
        (EVIDENCE / "webview-provider.txt").write_text(adb("shell", "dumpsys", "webviewupdate"))
        launch_dashboard()
        find_by_scroll("Asterion Browser")
        tap("Asterion Browser")
        wait_for_browser()
        tap("Browser menu")
        find_by_scroll("Tor network")
        tap("Tor network")
        tap("Embedded Tor (restricted browsing)")
        locate("HTTPS or v3 .onion address", attempts=12)
        await_tor(175, evidence)
        evidence["real_tor_route_verified"] = True
        tap("Close Tor")
        wait_for_browser()
        locate("Address and search")
        evidence["normal_browser_restored"] = True
    except Exception as error:
        evidence["error"] = str(error)
        record_failure()
        raise
    finally:
        (EVIDENCE / "tor-receipt.json").write_text(json.dumps(evidence, indent=2) + "\n")


if __name__ == "__main__":
    main()
