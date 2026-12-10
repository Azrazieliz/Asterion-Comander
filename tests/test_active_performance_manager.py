"""Asterion Control performance: verify operational, scoped actions and no APK release."""
from pathlib import Path

from fastapi.testclient import TestClient

from asterion_remote import github_bridge, app as app_module

ROOT=Path(__file__).resolve().parents[1]
NATIVE=ROOT/"android/app/src/main/java/com/asterion/control"


def source(name: str) -> str:
    return (NATIVE/name).read_text(encoding="utf-8")


def test_health_actions_modify_real_capture_workload():
    manager=source("PerformanceManager.java")
    capture=source("CaptureService.java")
    observation=source("AppObservation.java")
    activity=source("MainActivity.java")
    assert 'Math.max(MIN_FRAME_MS,PerformanceManager.observationIntervalMs())' in observation
    assert "PerformanceManager.captureIntervalMs()" in capture
    assert "PerformanceManager.jpegQuality()" in capture
    assert "framesEncoded++" in capture and "framesSkipped++" in capture
    policy=source("PerformancePolicy.java")
    assert '"thermal_severe_or_recovery"' in policy and '"memory_pressure"' in policy
    assert '"prioritize_foreground_app"' in policy
    assert 'BOOST_MS=20*60*1000L' in policy
    assert 'BOOST_DURATION_MS=PerformancePolicy.BOOST_MS' in manager
    boost=manager.split("static synchronized JSONObject prioritizeForegroundNow",1)[1].split("static synchronized void tick",1)[0]
    assert '.putLong("temporary_until",until)' in boost and '.putString("mode",' not in boost
    assert 'tune(budget.interval,budget.quality,budget.observation,mode,budget.reason)' in manager
    assert "PerformanceManager.prioritizeForegroundNow(this)" in activity
    assert "PerformanceManager.setMode(this,mode)" in activity


def test_thermal_safety_overrides_manual_full_mode():
    manager=source("PerformanceManager.java")
    policy=source("PerformancePolicy.java")
    assert 'thermal>=3?2:' in policy
    assert 'interval=Math.max(interval,950);quality=Math.min(quality,43);' in policy
    assert 'observation=Math.max(observation,18000);' in policy
    assert 'governor.update(mode,thermal,memoryKnown,pressure,' in manager
    # Behavioral assertions run the actual policy in the native partner JVM
    # workflow; this gate verifies the native capture uses its outputs.
    assert 'tune(budget.interval,budget.quality,budget.observation,mode,budget.reason)' in manager


def test_governor_never_force_stops_unrelated_apps_or_disables_cycles():
    manager=source("PerformanceManager.java")
    agent=source("AgentService.java")
    assert "killBackgroundProcesses" not in manager
    assert "setprop" not in manager
    assert "forceStopPackage" not in manager
    assert "PhoneDirectMcp.start(this)" in agent
    assert "cycles.tick()" not in manager
    assert "cycles.stop()" not in manager
    cycle=(ROOT/"android/app/src/main/java/com/asterion/control/ContinuationCycle.java").read_text(encoding="utf-8")
    assert 'if(!state.optBoolean("active",false)||"paused".equals(state.optString("state")))' in cycle
    assert 'if(!ledger.status().optBoolean("enabled",false))return status();' in cycle
    assert 'if("acknowledged".equals(current))' in cycle
    assert '"system_clock_control",false' in manager
    assert '"other_app_process_control",false' in manager


def test_existing_native_phone_and_private_bridge_reach_performance_actions():
    agent=source("AgentService.java")
    allowed=(ROOT/"asterion_remote/phone_bridge.py").read_text()
    for path in ("/performance/status","/performance/mode","/performance/optimize"):
        assert path in agent and path in allowed
    for op in ("phone_performance_status","phone_performance_mode",
               "phone_performance_optimize"):
        assert op in github_bridge.PHONE_NATIVE
    assert "mcp_gateway" not in (ROOT/"scripts/start_windows.ps1").read_text()


def test_windows_process_changes_are_only_for_managed_jobs():
    module=(ROOT/"asterion_remote/app.py").read_text()
    assert "for key, item in COMMANDS.items()" in module
    assert "psutil.BELOW_NORMAL_PRIORITY_CLASS" in module
    assert "'unrelated_apps_changed': False" in module
    assert "target.nice(item['_perf_saved_priority'])" in module
    assert "priority_changed_elsewhere" in module
    assert "ManagedJobPriority" in module


def test_non_windows_process_control_is_explicitly_unsupported():
    import pytest
    from fastapi import HTTPException
    if app_module.os.name=="nt":
        return
    with pytest.raises(HTTPException) as exc:
        app_module.manage_performance_priority(
            app_module.ManagedJobPriority(mode="favor_foreground"))
    assert exc.value.status_code==503
