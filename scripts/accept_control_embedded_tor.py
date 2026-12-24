"""Exercise the real embedded Tor route on a disposable Android emulator."""
from __future__ import annotations

import json
import time
import re
import ipaddress
import urllib.request

from accept_control_isolated_android_runtime import (
    EVIDENCE, adb, dump, find_by_scroll, launch_dashboard, locate,
    record_failure, tap, wait_for_browser,
)

VERIFIED = "Tor WebView exit verified · Restricted browser mode"


def snapshot():
    root = dump()
    text = [node.get("text", "") for node in root.iter("node")]
    state = [value for value in text if value.startswith("Tor") or "No direct fallback" in value or value.startswith("Verified Tor check IP: ")]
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
            checks=[v.removeprefix("Verified Tor check IP: ") for v in state if v.startswith("Verified Tor check IP: ")]
            if len(checks)==1:return str(ipaddress.ip_address(checks[0]))
        assert True not in go, "Tor enabled navigation before the official native and WebView proofs"
        if any("No direct fallback" in label for label in state):
            evidence["failed_closed_observed"] = True
            raise RuntimeError("Embedded Tor route held navigation: " + "; ".join(state))
        time.sleep(1.5)
    raise TimeoutError("Embedded Tor did not verify an actual route within the acceptance window")


TRACE="https://www.cloudflare.com/cdn-cgi/trace"
def trace_on_screen(seconds=35):
    deadline=time.monotonic()+seconds
    while time.monotonic()<deadline:
        values="\n".join(node.get("text","") for node in dump().iter("node"))
        ip=re.search(r"(?:^|\n)ip=([a-fA-F0-9:.]+)(?:\s|$)",values)
        country=re.search(r"(?:^|\n)loc=([A-Z]{2})(?:\s|$)",values)
        if ip and country:
            return {"ip":str(ipaddress.ip_address(ip[1])),"country":country[1]}
        time.sleep(1)
    raise RuntimeError("Independent public IP/country observation unavailable")

def open_trace(label):
    tap(label)
    # Both address bars are newly opened. Use the actual native Go action.
    adb("shell","input","text",TRACE)
    if label=="HTTPS or v3 .onion address":
        tap("Go")
    else:
        adb("shell","input","keyevent","66")
    return trace_on_screen()

def main():
    if adb("shell", "getprop", "ro.kernel.qemu").strip() != "1":
        raise RuntimeError("This Tor qualification is scoped to the disposable CI emulator")
    EVIDENCE.mkdir(exist_ok=True)
    evidence = {"real_tor_route_verified": False, "owner_phone_verified": False}
    try:
        (EVIDENCE / "webview-provider.txt").write_text(adb("shell", "dumpsys", "webviewupdate"))
        launch_dashboard()
        find_by_scroll("Browser")
        tap("Browser")
        wait_for_browser()
        # Obtain direct baseline through Control's normal browser, then
        # observe the same independent IP/country service through actual Tor.
        evidence["direct_exit"]=open_trace("Address and search")
        # Actual current native controls, read against BrowserActivity:
        # bottom navigation Menu -> Browser settings -> Hide IP · Tor.
        tap("Menu")
        find_by_scroll("Browser settings")
        tap("Browser settings")
        find_by_scroll("Hide IP · Tor")
        tap("Hide IP · Tor")
        tap("Private web through Tor (no setup, restricted browsing)")
        locate("HTTPS or v3 .onion address", attempts=12)
        tor_ip=await_tor(175,evidence)
        evidence["real_tor_route_verified"]=True
        # The Tor Project web endpoint is an actual external site that
        # observed the browser's exit IP. Compare it to the independent
        # Cloudflare direct observation; never infer a changed IP from a label.
        evidence["tor_exit"]={"ip":tor_ip,"observation":"https://check.torproject.org/api/ip"}
        evidence["public_ip_replaced"]=evidence["direct_exit"]["ip"]!=tor_ip
        assert evidence["public_ip_replaced"],"The actual Tor check IP equals the direct public IP"
        # Query geolocation of the public relay IP, not the owner's source IP.
        # This is optional evidence, not a condition for verified IP masking.
        try:
            request=urllib.request.Request("https://ipinfo.io/"+tor_ip+"/json",headers={"Accept":"application/json"})
            with urllib.request.urlopen(request,timeout=12) as result:
                data=json.loads(result.read(8192))
            if data.get("ip")==tor_ip and re.fullmatch(r"[A-Z]{2}",str(data.get("country",""))):
                evidence["tor_exit"]["country"]=data["country"]
                evidence["tor_exit"]["country_source"]="https://ipinfo.io/<verified Tor exit IP>/json"
                evidence["public_country_changed"]=evidence["direct_exit"]["country"]!=data["country"]
        except Exception:
            evidence["country_observation"]="unavailable"
        tap("Close Tor")
        wait_for_browser()
        locate("Address and search")
        evidence["normal_browser_restored"] = True
    except Exception as error:
        evidence["error"] = str(error)
        record_failure()
        raise
    finally:
        receipt=json.dumps(evidence, indent=2)
        (EVIDENCE / "tor-receipt.json").write_text(receipt + "\n")
        print(receipt,flush=True)


if __name__ == "__main__":
    main()
