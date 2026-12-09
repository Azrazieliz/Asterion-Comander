"""Report a correlated Control Shield comparison, not a workflow checkmark."""
from __future__ import annotations

import json
from pathlib import Path
import re
import sys

URL = "https://adblock.turtlecute.org/"
STATUS = {"blocked", "not_blocked"}
GROUPS = {"cosmetic": ("static", "dynamic"), "scripts": ("ads_js", "pagead_js")}


def _outcomes(site):
    if site.get("url") != URL or site.get("consistent") is not True:
        raise ValueError("unverified_site_rows")
    hosts = {}
    seen = 0
    for category in site["categories"]:
        for provider in category["providers"]:
            for item in provider["hosts"]:
                key = (category["id"], provider["id"], item["host"])
                if key in hosts or item["outcome"] not in STATUS:
                    raise ValueError("ambiguous_site_host_rows")
                hosts[key] = item["outcome"]
                seen += 1
                if seen > 512:raise ValueError("site_host_row_budget")
    local = {group: {key: site[group][key] for key in keys} for group, keys in GROUPS.items()}
    for group in local.values():
        if not set(group.values()) <= STATUS:raise ValueError("unclassified_local_bait")
    values = list(hosts.values()) + [v for group in local.values() for v in group.values()]
    metrics = {"total": len(values), "blocked": values.count("blocked"), "not_blocked": values.count("not_blocked")}
    if not hosts or site.get("host_rows") != len(hosts) or site.get("metrics") != metrics:
        raise ValueError("unverified_site_totals")
    return hosts, local, metrics


def analyze(receipt):
    result = {"comparable": False, "reported_status": receipt.get("status", "missing"),
              "limitation": "Blocked host rows can include common DNS, TLS or network failures."}
    try:
        if receipt.get("url") != URL or receipt.get("engine") != "Asterion Control BrowserActivity":
            raise ValueError("wrong_benchmark_origin_or_engine")
        arms = [receipt["shield_off"], receipt["shield_on"]]
        result["arms"] = [arm["status"] for arm in arms]
        if receipt.get("status") != "both_runs_measured" or any(arm["status"] != "measured" for arm in arms):
            raise ValueError("inconclusive_benchmark")
        filters = []
        for enabled, arm in zip((False, True), arms):
            for edge in ("filters_at_start", "filters_at_end"):
                sample = arm[edge]
                state = sample["subscriptions_loaded"]
                if sample["shield_enabled"] is not enabled or type(state) is not bool:
                    raise ValueError("shield_or_subscription_state_mismatch")
                digest = sample["sha256"]
                if state and not re.fullmatch(r"[a-f0-9]{64}", digest):
                    raise ValueError("unknown_filter_generation")
                filters.append((state, digest, sample["network_rules_including_bootstrap"]))
        if any(state != filters[0] for state in filters):
            raise ValueError("filter_generation_changed_between_arms")
        (off, off_baits, off_metrics), (on, on_baits, on_metrics) = [_outcomes(a["site"]) for a in arms]
        if off.keys() != on.keys() or arms[0]["site"]["version"] != arms[1]["site"]["version"]:
            raise ValueError("benchmark_suite_changed")
        changed = [(key, off[key], on[key]) for key in off if off[key] != on[key]]
        result.update(comparable=True, full_subscriptions_active=filters[0][0],
                      shield_off=off_metrics, shield_on=on_metrics,
                      cosmetic={key: [off_baits["cosmetic"][key], on_baits["cosmetic"][key]]
                                for key in GROUPS["cosmetic"]},
                      scripts={key: [off_baits["scripts"][key], on_baits["scripts"][key]]
                               for key in GROUPS["scripts"]},
                      unchanged_blocked_hosts=sum(off[k] == on[k] == "blocked" for k in off),
                      newly_blocked_hosts=sum(before=="not_blocked" for _,before,_ in changed),
                      unblocked_hosts=sum(before=="blocked" for _,before,_ in changed),
                      intercepted_requests=[a["tab"]["intercepted_requests"] for a in arms])
    except ValueError as exc:
        result["reason"] = str(exc)
    except (KeyError, TypeError, AttributeError):
        result["reason"] = "incomplete_benchmark_receipt"
    return result


if __name__ == "__main__":
    path = Path(sys.argv[1])
    if path.stat().st_size > 1_000_000:raise SystemExit("Benchmark receipt exceeds inspection budget")
    print(json.dumps(analyze(json.loads(path.read_bytes())), indent=2))
