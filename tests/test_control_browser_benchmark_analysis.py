from scripts.analyze_control_browser_benchmark import URL, analyze


def fixture():
    fingerprint = "a" * 64
    def arm(enabled):
        ad = "blocked" if enabled else "not_blocked"
        filters = {"shield_enabled":enabled, "subscriptions_loaded":True, "sha256":fingerprint,
                   "network_rules_including_bootstrap":1500}
        return {"status":"measured", "filters_at_start":dict(filters), "filters_at_end":dict(filters),
            "tab":{"intercepted_requests":3 if enabled else 0},
            "site":{"url":URL,"version":"test","consistent":True,"host_rows":2,
                    "metrics":{"total":6,"blocked":3 if enabled else 1,"not_blocked":3 if enabled else 5},
                    "cosmetic":{"static":ad,"dynamic":"not_blocked"},
                    "scripts":{"ads_js":"not_blocked","pagead_js":"not_blocked"},
                    "categories":[{"id":"ads","providers":[{"id":"test","hosts":[
                        {"host":"dns-blocked.example","outcome":"blocked"},
                        {"host":"matched.example","outcome":ad}]}]}]}}
    return {"url":URL,"engine":"Asterion Control BrowserActivity","status":"both_runs_measured",
            "shield_off":arm(False),"shield_on":arm(True)}


def test_paired_score_separates_host_baseline_from_new_blocks_and_baits():
    result=analyze(fixture())
    assert result["comparable"] and result["unchanged_blocked_hosts"]==1
    assert result["newly_blocked_hosts"]==1 and result["unblocked_hosts"]==0
    assert result["cosmetic"]["static"]==["not_blocked","blocked"]
    assert result["intercepted_requests"]==[0,3]


def test_stable_each_arm_but_different_generation_is_not_comparable():
    receipt=fixture()
    for edge in ("filters_at_start","filters_at_end"):
        receipt["shield_on"][edge]["sha256"]="b"*64
    assert analyze(receipt)["reason"]=="filter_generation_changed_between_arms"


def test_exact_url_and_completed_site_states_are_required():
    receipt=fixture()
    receipt["shield_off"]["site"]["url"]=URL+"#untrusted"
    assert analyze(receipt)["reason"]=="unverified_site_rows"
    receipt=fixture()
    receipt["shield_off"]["site"]["metrics"]["blocked"]=6
    assert analyze(receipt)["reason"]=="unverified_site_totals"
